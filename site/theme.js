// Light/dark switch. Loaded in <head> so a remembered choice applies before
// the first paint. With no choice the page follows the system setting.
(function () {
  var root = document.documentElement;
  var dark = window.matchMedia("(prefers-color-scheme: dark)");
  var saved = null;
  try { saved = localStorage.getItem("theme"); } catch (e) {}
  if (saved === "light" || saved === "dark") root.dataset.theme = saved;

  function current() {
    return root.dataset.theme || (dark.matches ? "dark" : "light");
  }

  // <picture> sources pick light or dark screenshots by media query; point
  // them at the chosen theme instead.
  function sync() {
    var theme = root.dataset.theme;
    document.querySelectorAll('source[data-dark], source[media="(prefers-color-scheme: dark)"]').forEach(function (s) {
      s.dataset.dark = "";
      s.media = theme ? (theme === "dark" ? "all" : "not all") : "(prefers-color-scheme: dark)";
    });
    var next = current() === "dark" ? "light" : "dark";
    document.querySelectorAll(".theme-toggle").forEach(function (b) {
      b.setAttribute("aria-label", "Switch to " + next + " theme");
      b.title = "Switch to " + next + " theme";
    });
  }

  document.addEventListener("DOMContentLoaded", function () {
    sync();
    document.querySelectorAll(".theme-toggle").forEach(function (b) {
      b.addEventListener("click", function () {
        var theme = current() === "dark" ? "light" : "dark";
        // Picking the system's own theme goes back to following it.
        if (theme === (dark.matches ? "dark" : "light")) delete root.dataset.theme;
        else root.dataset.theme = theme;
        try {
          if (root.dataset.theme) localStorage.setItem("theme", theme);
          else localStorage.removeItem("theme");
        } catch (e) {}
        sync();
      });
    });
  });
  dark.addEventListener("change", sync);
})();
