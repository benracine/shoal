/**
 * ArrowLeft / ArrowRight follow the chapter page-turn links already on the
 * page (DOC_NAV order via .chapter-prev / .chapter-next). One nav story.
 *
 * On the viewer page, a .chapter-next points at Home. Never steal arrows while
 * focus is inside the Rerun host (#viewer), a canvas, or an iframe.
 */
(function () {
  function isTypingTarget(el) {
    if (!el || el === document.body) {
      return false;
    }
    var tag = el.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
      return true;
    }
    if (el.isContentEditable) {
      return true;
    }
    return false;
  }

  function isRerunSurface(el) {
    if (!el || el === document.body || el === document.documentElement) {
      return false;
    }
    var tag = el.tagName;
    if (tag === "CANVAS" || tag === "IFRAME") {
      return true;
    }
    if (typeof el.closest === "function" && el.closest("#viewer")) {
      return true;
    }
    return false;
  }

  document.addEventListener("keydown", function (event) {
    if (event.defaultPrevented) {
      return;
    }
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) {
      return;
    }
    if (isTypingTarget(event.target) || isRerunSurface(event.target)) {
      return;
    }

    var link = null;
    if (event.key === "ArrowLeft") {
      link = document.querySelector("a.chapter-prev");
    } else if (event.key === "ArrowRight") {
      link = document.querySelector("a.chapter-next");
    } else {
      return;
    }

    if (!link || !link.getAttribute("href")) {
      return;
    }
    event.preventDefault();
    window.location.assign(link.href);
  });
})();
