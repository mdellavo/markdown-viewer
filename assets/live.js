// markdown-viewer live reload. The page says which version it shows when it
// connects (data-version); when the source changes, the server sends just
// the top-level blocks that changed and how far the ones below moved (a
// "patch"), or the whole page when this page's version isn't the one the
// patch starts from. This draws diagrams and math for the new blocks only,
// swaps them in, and tells the UI which block changed first (`mdv:updated`).
// It also follows `--goto` requests, and when the server stops it closes the
// window (if markdown-viewer opened it) or says so.
(function () {
  var script = document.currentScript;
  var closeOnExit = script && script.dataset.closeOnExit === "true";
  var doc = (script && script.dataset.doc) || "";
  var body = document.querySelector(".markdown-body");
  // The version of the document on the page.
  var current = (script && script.dataset.version) || "";
  // Updates are applied one after another, in order.
  var queue = Promise.resolve();
  var events = null;

  // `--debug`: tell the server what happens to this page (it prints it).
  var debug = script && script.dataset.debug === "true";
  function report(event, detail) {
    if (!debug) return;
    try {
      fetch("/__mdv/log", {
        method: "POST",
        headers: { "Content-Type": "application/json", "X-MDV": "1" },
        body: JSON.stringify({ doc: doc, event: event, detail: detail ? String(detail) : "" }),
        keepalive: true
      }).catch(function () {});
    } catch (e) {}
  }
  if (debug) {
    report("opened", location.href + (window.mdvNative ? " (native window)" : ""));
    window.addEventListener("load", function () {
      report("loaded", Math.round(performance.now()) + " ms");
    });
    document.addEventListener("visibilitychange", function () {
      report(document.visibilityState);
    });
    window.addEventListener("focus", function () { report("focused"); });
    window.addEventListener("blur", function () { report("unfocused"); });
    window.addEventListener("pagehide", function (e) {
      report(e.persisted ? "left (kept in history)" : "closed or left");
    });
    window.addEventListener("error", function (e) {
      report("script error", (e.message || e) + (e.filename ? " at " + e.filename + ":" + e.lineno : ""));
    });
    window.addEventListener("unhandledrejection", function (e) {
      report("unhandled rejection", e.reason && (e.reason.stack || e.reason));
    });
  }

  // A place to prepare content off the page: inert, so its images, video
  // and audio aren't fetched until it's on the page.
  function staging() {
    return document.createElement("template").content;
  }

  function parse(html) {
    var tpl = document.createElement("template");
    tpl.innerHTML = html;
    return Array.prototype.slice.call(tpl.content.children);
  }

  // Draw diagrams and math (and add copy buttons) in new content.
  function enhance(container) {
    return Promise.all((window.mdvEnhancers || []).map(function (render) {
      return render(container);
    }));
  }

  // Folding a callout is the reader's choice, not a change to the
  // document: keep it across updates (see ui.js setFold).
  function saveFolds(container) {
    var saved = [];
    container.querySelectorAll(".callout").forEach(function (c, i) {
      var orig = c.getAttribute("data-mdv-fold-orig");
      if (orig === null) return;
      saved.push([i, c.getAttribute("data-callout-fold")]);
      c.setAttribute("data-callout-fold", orig);
      c.removeAttribute("data-mdv-fold-orig");
    });
    return saved;
  }
  function restoreFolds(container, saved) {
    var callouts = container.querySelectorAll(".callout");
    saved.forEach(function (s) {
      var c = callouts[s[0]];
      if (!c) return;
      c.setAttribute("data-mdv-fold-orig", c.getAttribute("data-callout-fold"));
      c.setAttribute("data-callout-fold", s[1]);
    });
  }

  // Folded parts of a [TOC]: the reader's choice, kept across updates.
  // Each fold is known by the heading it's for ("" for the whole list).
  function tocKey(details) {
    var link = details.querySelector(":scope > summary > a");
    return link ? link.getAttribute("href") : "";
  }
  function saveTocFolds(container) {
    var closed = [];
    container.querySelectorAll(".mdv-toc details:not([open])").forEach(function (d) {
      closed.push(tocKey(d));
      d.open = true;
    });
    return closed;
  }
  function restoreTocFolds(container, closed) {
    if (!closed.length) return;
    container.querySelectorAll(".mdv-toc details").forEach(function (d) {
      if (closed.indexOf(tocKey(d)) !== -1) d.open = false;
    });
  }

  // Sorted tables (ui.js): back to the file's order around updates, so
  // comparisons and source positions match the server's markup.
  function saveSorts(container) {
    return window.mdvSort ? window.mdvSort.save(container) : [];
  }
  function restoreSorts(container, saved) {
    if (window.mdvSort && saved.length) window.mdvSort.restore(container, saved);
  }

  // Undo transient UI decoration so it doesn't count as a change.
  function clean(container) {
    container.querySelectorAll(".mdv-flash, [class*='mdv-git-']").forEach(function (n) {
      n.classList.remove("mdv-flash", "mdv-git-added", "mdv-git-modified", "mdv-git-deleted");
      if (!n.getAttribute("class")) n.removeAttribute("class");
    });
  }

  // The whole page (on connecting, when the page is out of date): replace
  // the page only if it differs, and never jump to a "change".
  function fullSync(blocks) {
    var next = staging();
    blocks.forEach(function (b) { next.appendChild(b); });
    // Wait for the page's own first render (diagrams, math) first, or a
    // half-drawn page would compare as changed; its drawings are then
    // remembered, so drawing the copy is quick.
    return Promise.all(window.mdvInitial || []).then(function () { return enhance(next); }).then(function () {
      var folds = saveFolds(body);
      var sorts = saveSorts(body);
      var tocFolds = saveTocFolds(body);
      clean(body);
      var same = body.children.length === next.children.length &&
        Array.prototype.every.call(body.children, function (c, i) { return c.isEqualNode(next.children[i]); });
      if (!same) body.replaceChildren.apply(body, Array.prototype.slice.call(next.childNodes));
      restoreFolds(body, folds);
      restoreSorts(body, sorts);
      restoreTocFolds(body, tocFolds);
      document.dispatchEvent(new CustomEvent("mdv:updated", { detail: { changed: null } }));
    });
  }

  // Move the source positions in `node` (and inside it) down `by` lines.
  function shiftPositions(node, by) {
    var nodes = [node].concat(Array.prototype.slice.call(node.querySelectorAll("[data-sourcepos]")));
    nodes.forEach(function (n) {
      var pos = n.getAttribute("data-sourcepos");
      if (!pos) return;
      n.setAttribute("data-sourcepos", pos.replace(/(\d+)(:\d+)/g, function (m, line, rest) {
        return (+line + by) + rest;
      }));
    });
  }

  // Apply a patch: false if it doesn't fit this page (then get it all).
  function applyPatch(p) {
    if (p.from !== current || body.children.length !== p.before) return Promise.resolve(false);
    var fresh = staging();
    parse(p.html).forEach(function (b) { fresh.appendChild(b); });
    return enhance(fresh).then(function () {
      var folds = saveFolds(body);
      var sorts = saveSorts(body);
      var tocFolds = saveTocFolds(body);
      var x = window.scrollX, y = window.scrollY;
      var after = body.children[p.start + p.removed] || null;
      for (var i = 0; i < p.removed; i++) body.children[p.start].remove();
      var added = fresh.children.length;
      Array.prototype.slice.call(fresh.children).forEach(function (n) { body.insertBefore(n, after); });
      // Unchanged blocks below the edit: their lines moved.
      if (p.shift) {
        for (var t = p.start + added; t < body.children.length; t++) shiftPositions(body.children[t], p.shift);
      }
      restoreFolds(body, folds);
      restoreSorts(body, sorts);
      restoreTocFolds(body, tocFolds);
      window.scrollTo(x, y);
      var changed = p.removed || added ? body.children[p.start] || body.lastElementChild : null;
      document.dispatchEvent(new CustomEvent("mdv:updated", { detail: { changed: changed } }));
      return true;
    });
  }

  function later(work) {
    queue = queue.then(work).catch(function (err) {
      console.error("markdown-viewer:", err);
      report("update failed", err && (err.stack || err));
    });
  }

  function connect(have) {
    if (events) events.close();
    events = new EventSource("/__mdv/events?doc=" + encodeURIComponent(doc) + "&have=" + encodeURIComponent(have));
    events.addEventListener("update", function (e) {
      var id = e.lastEventId, html = e.data;
      later(function () {
        return fullSync(parse(html)).then(function () { current = id; report("updated", "whole page, version " + id); });
      });
    });
    events.addEventListener("patch", function (e) {
      var id = e.lastEventId, patch = JSON.parse(e.data);
      later(function () {
        return applyPatch(patch).then(function (applied) {
          report(applied ? "patched" : "patch didn't fit; reloading", "version " + id);
          if (applied) current = id;
          // Out of step (shouldn't happen): start again with the whole page.
          else connect("");
        });
      });
    });
    // `markdown-viewer --goto file:line`: show that line, opening the
    // document first if this page shows another one.
    events.addEventListener("goto", function (e) {
      var msg = JSON.parse(e.data);
      report("goto", msg.doc + ":" + msg.line);
      if (msg.doc === doc) {
        document.dispatchEvent(new CustomEvent("mdv:goto", { detail: { line: msg.line } }));
      } else {
        location.href = "/" + msg.doc.split("/").map(encodeURIComponent).join("/") + "#mdv-line-" + msg.line;
      }
    });

    events.addEventListener("close", function () {
      events.close();
      report("server stopping", closeOnExit ? "closing the window" : "showing the banner");
      // Browsers only allow this for windows that haven't navigated; if it's
      // refused (or this is a tab the user owns), the banner explains instead.
      // The viewer's own windows close themselves when asked.
      if (closeOnExit && window.mdvNative && window.ipc) window.ipc.postMessage("close");
      else if (closeOnExit) window.close();
      setTimeout(showStopped, 150);
    });

    events.addEventListener("error", function () {
      document.title = document.title.replace(/^(⚠ )?/, "⚠ ");
      report("stream lost");
    });
    events.addEventListener("open", function () {
      document.title = document.title.replace(/^⚠ /, "");
      report("stream connected");
    });
  }
  connect(current);

  function showStopped() {
    document.title = document.title.replace(/^(⚠ )?/, "⚠ ");
    if (document.getElementById("mdv-stopped")) return;
    var bar = document.createElement("div");
    bar.id = "mdv-stopped";
    bar.className = "mdv-ui";
    bar.textContent = "markdown-viewer stopped. This page no longer updates.";
    bar.setAttribute("role", "status");
    bar.style.cssText = "position:sticky;top:0;z-index:25;padding:8px 16px;" +
      "font:14px -apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;" +
      "text-align:center;background:#fff8c5;color:#3b2300;" +
      "border-bottom:1px solid #d4a72c66";
    document.body.insertBefore(bar, document.body.firstChild);
  }
})();
