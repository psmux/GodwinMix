// The element a panel puts on the page when only its tab loads with it. The
// panel's own module is fetched the first time the element is shown.

function define(panel, cls) {
  customElements.define(panel.tag, cls);
  window.godwinmixPanels?.push(cls);
}

/** `load` resolves to a module whose `mount(el)` sets `el.view`. */
export function lazyPanel(panel, load) {
  define(panel, class extends HTMLElement {
    static get panel() { return { ...panel }; }
    setClient(c) { this.client = c; }
    connectedCallback() { load().then((m) => m.mount(this)); }
    disconnectedCallback() { this.view?.stop(); }
    setWorkspaceActive(on) { this.view?.[on ? "start" : "stop"](); }
  });
}

/** `load` defines the element `viewTag`, put inside this one once loaded. */
export function lazyView(panel, viewTag, load) {
  define(panel, class extends HTMLElement {
    static get panel() { return { ...panel }; }
    setClient(client) {
      this.client = client;
      this.view?.setClient(client);
    }
    connectedCallback() {
      if (this.view) return this.append(this.view);
      load().then(() => {
        if (this.view || !this.isConnected) return;
        this.view = document.createElement(viewTag);
        this.view.setClient(this.client);
        if (this.active !== undefined) this.view.setWorkspaceActive?.(this.active);
        this.append(this.view);
      });
    }
    setWorkspaceActive(active) {
      this.active = active;
      this.view?.setWorkspaceActive?.(active);
    }
  });
}
