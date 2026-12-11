# Shoal prose book

Build the prose docs with pinned mdBook. Keep existing chapter URLs and published anchors; the new Results chapter links the existing Results board. Keep the shared site destinations and style, with native book contents, search, copy and chapter movement. StrictDoc, Rustdoc and the replays remain separate. Verify the built Pages artifact, including the chapter and subsection URLs used by existing links.

The native book arrows, keyboard shortcuts, and the site's horizontal swipe all follow the same reading path from Contents through the numbered chapters to Rust API. Keep the original chart at `/ops.html`. Reference pages are available in the sidebar; the numbered path does not require reading them. Swipes on tables, editors, and preview controls remain local to those elements.

Below 620 CSS pixels, opening the table of contents displays a scrollable drawer below the book toolbar without moving the page or shared header. The toolbar stays available to close the drawer, and selecting a chapter returns to the full-width reading view. At and above 620 pixels, keep the side-by-side layout.

The Rust API tab shows the generated `shoal-environment` reference inside the shared Shoal layout. The crate chooser switches the embedded reference without leaving the tab. Rustdoc keeps its own search, links, and theme picker; new visitors start in Ayu. Individual generated URLs remain available for sharing.
