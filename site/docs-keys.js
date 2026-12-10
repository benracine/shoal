/**
 * ArrowLeft / ArrowRight follow the chapter page-turn links already on the
 * page (DOC_NAV order via .chapter-prev / .chapter-next). One nav story.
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

  document.addEventListener("keydown", function (event) {
    if (event.defaultPrevented) {
      return;
    }
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) {
      return;
    }
    if (isTypingTarget(event.target)) {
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
