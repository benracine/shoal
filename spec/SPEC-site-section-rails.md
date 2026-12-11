# Site section navigation

The shared tabs are Docs, Rust API, and Results. Results opens the paired Rerun demo and stays selected in JavaScript and Bevy. The Docs chapter named Results still opens the strategy sweep. Page turns go through the numbered Docs chapters, Rust API, Rerun, JavaScript, and Bevy when bundled. Give the three replay pages one renderer navigation per page, in a sticky left rail on desktop and a compact row on narrow screens. Use the same links and selected page marker at both sizes, with the existing elapsed-time handoff. The reference replay continues to hide the renderer picker.

The Rust API landing page lists the four crates alphabetically in a left rail on desktop and a wrapping row below the header on narrow screens. A collapsed Crates list fits into the native Rustdoc sidebar without replacing its search, item navigation, or return links. Preserve direct links and normal page navigation without JavaScript.

On touch screens, horizontal gestures on viewer titles and introductory prose turn pages in the same order as the desktop arrow keys. Do not change touch behavior on the canvases, player controls, or horizontally scrollable tables.

Each strip opts into its own layout. The Start here links can wrap across a row; grouped Docs lists use normal document flow.
