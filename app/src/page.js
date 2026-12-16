(() => {
  const invoke = (cmd, args) => window.__TAURI_INTERNALS__.invoke(cmd, args);

  // YouTube Music's header turns solid, with its own line, when the page is scrolled or the song page is open; the
  // app's bar draws its line only while it isn't. Read once its 0.2 s fade has finished.
  let solid;
  const header = () => {
    const background = document.querySelector("#nav-bar-background");
    const now = !!background && getComputedStyle(background).opacity > 0.5;
    if (now !== solid) invoke("header", { solid: (solid = now) });
  };
  const changes = new MutationObserver(() => setTimeout(header, 250));
  const layoutReady = new MutationObserver(() => {
    const layout = document.querySelector("ytmusic-app-layout");
    if (!layout) return;
    layoutReady.disconnect();
    changes.observe(layout, { attributes: true });
    header();
  });
  layoutReady.observe(document, { childList: true, subtree: true });

  // The song and its play/next handlers, as YouTube Music publishes them through the standard Media Session API.
  const session = navigator.mediaSession;
  const handlers = {};
  const setActionHandler = session.setActionHandler.bind(session);
  session.setActionHandler = (action, handler) => {
    handlers[action] = handler;
    setActionHandler(action, handler);
  };

  let sent;
  const report = () => {
    const m = session.metadata;
    const media = document.querySelector("video");
    const song = m && {
      title: m.title,
      artist: m.artist,
      album: m.album,
      artwork: m.artwork.at(-1)?.src ?? "",
      playing: !!media && !media.paused,
    };
    const key = JSON.stringify(song);
    if (key !== sent) invoke("media", { song: song ?? null }).then(() => (sent = key));
  };
  const metadata = Object.getOwnPropertyDescriptor(MediaSession.prototype, "metadata");
  Object.defineProperty(session, "metadata", {
    get: () => metadata.get.call(session),
    set: (value) => {
      metadata.set.call(session, value);
      report();
    },
  });
  for (const event of ["play", "pause", "ended", "emptied", "loadeddata"]) document.addEventListener(event, report, true);

  Object.defineProperty(window, "__ytmMedia", {
    value: (action) => {
      if (handlers[action]) return handlers[action]({ action });
      const media = document.querySelector("video");
      if (action === "play") media?.play();
      if (action === "pause") media?.pause();
    },
  });
})();
