# Shoal book build

Run `just docs` with mdBook 0.5.2 on PATH. The build stages the existing prose in `docs/` and assembles a native mdBook contents list from the site’s chapter order. The build does not change repository-relative links in the Markdown source. StrictDoc and Rustdoc have their own builds.

The Mermaid sequence in `docs/architecture.md` is the source. Pages serves its checked-in SVG so readers can see the diagram without JavaScript or a CDN. If the sequence changes, regenerate the image with Mermaid CLI 11.12.0:

```sh
sed -n '/^```mermaid$/,/^```$/p' docs/architecture.md | sed '1d;$d' > /tmp/shoal-sequence.mmd
npx --package @mermaid-js/mermaid-cli@11.12.0 mmdc -t dark -b transparent -i /tmp/shoal-sequence.mmd -o docs/images/shoal-sequence.svg
python3 - <<'PY'
from hashlib import sha256
from pathlib import Path
image = Path("docs/images/shoal-sequence.svg")
digest = sha256(Path("/tmp/shoal-sequence.mmd").read_bytes()).hexdigest()
image.write_text(image.read_text().replace("<svg ", f'<svg data-source-sha256="{digest}" ', 1))
PY
```
