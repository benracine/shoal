// Enhance fenced examples without changing what readers can select or copy.
if (navigator.clipboard?.writeText) {
  for (const code of document.querySelectorAll("main.doc pre > code")) {
    // Remove only the boundary newlines inserted by the Markdown renderer.
    const source = code.textContent.replace(/^\n|\n$/g, "");
    code.textContent = source;
    const block = code.parentElement;
    const frame = document.createElement("div");
    frame.className = "code-copy";
    block.before(frame);
    frame.append(block);

    const button = document.createElement("button");
    button.type = "button";
    button.className = "code-copy-button";
    button.setAttribute("aria-label", "Copy code");
    button.title = "Copy code";
    button.innerHTML = '<svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/></svg>';

    const status = document.createElement("span");
    status.className = "code-copy-status";
    status.setAttribute("role", "status");
    frame.append(button, status);

    let hideStatus;
    button.addEventListener("click", async () => {
      clearTimeout(hideStatus);
      try {
        await navigator.clipboard.writeText(source);
        status.textContent = "Copied";
      } catch {
        status.textContent = "Select the code to copy it";
      }
      hideStatus = setTimeout(() => { status.textContent = ""; }, 2500);
    });
  }
}
