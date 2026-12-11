"use strict";

// Exercise the actual shared script with touch and keyboard events.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const source = fs.readFileSync(path.join(__dirname, "../site/docs-keys.js"), "utf8");

function scenario({ hasChapter = true, hasNext = true, hasView = false, hasBook = false, narrowBook = true } = {}) {
  const routes = [];
  const events = new Map();
  const body = { closest: () => null };
  const wrapper = { closest: () => null, parentElement: body };
  const chapter = { parentElement: wrapper, contains: (el) => el.parentElement === chapter };
  const link = (href) => ({ href, getAttribute: () => href });
  let focusSearch;
  const drawer = { checked: true, click() { this.checked = !this.checked; } };
  const document = {
    body,
    getElementById(id) {
      if (!hasBook) return null;
      if (id === "mdbook-content") return {querySelector: () => chapter};
      if (id === "mdbook-searchbar") return {addEventListener: (_, handler) => { focusSearch = handler; }};
      if (id === "mdbook-sidebar-toggle-anchor") return drawer;
      throw new Error(`Unexpected ID: ${id}`);
    },
    addEventListener: (kind, handler) => events.set(kind, handler),
    querySelector(selector) {
      if (selector === "details.contents-picker") return null;
      if (selector.startsWith("main.")) return hasChapter ? chapter : null;
      if (selector === "main[data-page-turn]") return hasView ? chapter : null;
      if (selector === "a.chapter-prev") return hasBook ? null : link("/previous");
      if (selector === "a.chapter-next") return hasNext && !hasBook ? link("/next") : null;
      if (selector === "a.nav-chapters.previous") return link("/book-previous");
      if (selector === "a.nav-chapters.next") return link("/book-next");
      throw new Error(`Unexpected selector: ${selector}`);
    },
  };
  const window = {
    innerWidth: 390,
    matchMedia: () => ({matches: narrowBook}),
    location: { assign: (href) => routes.push(href) },
    getSelection: () => "",
    getComputedStyle: (el) => ({ overflowX: el.overflowX }),
  };
  vm.runInNewContext(source, { document, window });
  const fire = (kind, event) => events.get(kind)?.(event);
  const touch = (clientX, clientY, identifier = 1) => ({ clientX, clientY, identifier });
  return {
    routes,
    drawer,
    focusSearch,
    fire,
    touch,
    start(x, y, props = {}) {
      const target = { closest: () => null, parentElement: chapter, ...props };
      fire("touchstart", { target, touches: [touch(x, y)] });
    },
    startMargin(x, y, wrapped = false) {
      fire("touchstart", { target: wrapped ? wrapper : body, touches: [touch(x, y)] });
    },
    end(x, y, onCancel = () => {}) {
      fire("touchend", { touches: [], changedTouches: [touch(x, y)], cancelable: true, preventDefault: onCancel });
    },
    key(key, target = body) {
      fire("keydown", { key, target, preventDefault() {} });
    },
  };
}

const cases = [
  ["swipe left", {}, (s) => { s.start(250, 120); s.end(150, 120); }, ["/next"]],
  ["swipe right", {}, (s) => { s.start(100, 120); s.end(220, 120); }, ["/previous"]],
  ["blank margin", {}, (s) => { s.startMargin(40, 120); s.end(240, 120); }, ["/previous"]],
  ["blank chapter wrapper", {}, (s) => { s.startMargin(40, 120, true); s.end(240, 120); }, ["/previous"]],
  ["edge on blank margin", {}, (s) => { s.startMargin(10, 120); s.end(230, 120); }, []],
  ["vertical", {}, (s) => { s.start(190, 120); s.end(195, 260); }, []],
  ["diagonal", {}, (s) => { s.start(190, 120); s.end(290, 210); }, []],
  ["screen edge", {}, (s) => { s.start(10, 120); s.end(210, 120); }, []],
  ["header", {}, (s) => { s.start(100, 120, { parentElement: null }); s.end(230, 120); }, []],
  ["table or navigation", {}, (s) => { s.start(100, 120, { closest: () => ({}) }); s.end(230, 120); }, []],
  ["horizontal scrolling", {}, (s) => {
    s.start(100, 120, { scrollWidth: 500, clientWidth: 200, overflowX: "auto" });
    s.end(230, 120);
  }, []],
  ["two fingers", {}, (s) => {
    s.start(100, 120);
    s.fire("touchstart", { touches: [s.touch(100, 120), s.touch(130, 120, 2)] });
    s.end(230, 120);
  }, []],
  ["cancelled", {}, (s) => { s.start(100, 120); s.fire("touchcancel", {}); s.end(230, 120); }, []],
  ["view prose joins reading order", { hasChapter: false, hasView: true }, (s) => {
    s.start(100, 120); s.end(230, 120);
  }, ["/previous"]],
  ["viewer gestures stay on the player", { hasChapter: false, hasView: true }, (s) => {
    const player = { closest: (selector) => selector.includes("#viewer") ? {} : null };
    s.start(100, 120, player); s.end(230, 120);
    s.key("ArrowRight", player);
  }, []],
  ["book swipe follows native links", {hasChapter:false, hasBook:true}, (s) => { s.start(250, 120); s.end(150, 120); }, ["/book-next"]],
  ["book arrows are left to mdBook", {hasChapter:false, hasBook:true}, (s) => s.key("ArrowRight"), []],
  ["book table keeps its gesture", {hasChapter:false, hasBook:true}, (s) => {
    s.start(250, 120, {closest: (selector) => selector.includes(", table,") ? {} : null});
    s.end(150, 120);
  }, []],
  ["reference page", { hasChapter: false }, (s) => { s.start(100, 120); s.end(230, 120); }, []],
  ["last chapter", { hasNext: false }, (s) => { s.start(250, 120); s.end(150, 120); }, []],
  ["keyboard", {}, (s) => { s.key("ArrowRight"); s.key("ArrowLeft"); }, ["/next", "/previous"]],
];

for (const [name, options, action, expected] of cases) {
  const state = scenario(options);
  action(state);
  assert.deepEqual(state.routes, expected, name);
}

const phoneSearch = scenario({hasBook: true});
phoneSearch.focusSearch();
assert.equal(phoneSearch.drawer.checked, false, "phone search closes the drawer");
phoneSearch.focusSearch();
assert.equal(phoneSearch.drawer.checked, false, "search does not open a closed drawer");
const desktopSearch = scenario({hasBook: true, narrowBook: false});
desktopSearch.focusSearch();
assert.equal(desktopSearch.drawer.checked, true, "desktop search leaves the sidebar open");

const linkedText = scenario();
let canceled = false;
const linkTarget = { closest: (selector) => selector.split(", ").includes("a") ? {} : null };
linkedText.start(250, 120, linkTarget);
linkedText.end(150, 120, () => { canceled = true; });
assert.deepEqual(linkedText.routes, ["/next"], "long swipes can start on text links");
assert.equal(canceled, true, "a recognized swipe cancels the synthetic click");
const tap = scenario();
tap.start(150, 120, linkTarget);
tap.end(150, 120, () => assert.fail("an ordinary tap must not be canceled"));
assert.deepEqual(tap.routes, [], "ordinary link taps do not turn pages");

const results = fs.readFileSync(path.join(__dirname, "../site/ops.html"), "utf8");
assert.match(results, /<figcaption>/, "Results must explain the sweep without JavaScript");
assert.doesNotMatch(results, /<script[^>]+ops\.js/, "Results must not load the old 10-seed table");
console.log(`${cases.length} navigation cases and the Results checks passed`);
