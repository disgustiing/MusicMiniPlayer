const labels = {
  prev: /^(предыдущ(ий|ая) (трек|песня|композиция)|previous( track| song)?)$/i,
  next: /^(следующ(ий|ая) (трек|песня|композиция)|next( track| song)?)$/i,
  toggle: /^(воспроизведение|воспроизвести|пауза|приостановить|продолжить|play|pause|resume)$/i,
};

function label(button) {
  return (button.getAttribute("aria-label") || button.title || "").trim();
}

function controls() {
  const buttons = Array.from(document.querySelectorAll("button"));
  for (const next of buttons.filter(button => labels.next.test(label(button)))) {
    for (let group = next.parentElement; group && group !== document.body; group = group.parentElement) {
      const siblings = Array.from(group.querySelectorAll("button"));
      const prev = siblings.find(button => labels.prev.test(label(button)));
      if (!prev) continue;
      const toggles = siblings.filter(button => labels.toggle.test(label(button)));
      if (toggles.length === 1) return { prev, next, toggle: toggles[0] };
      if (toggles.length > 1) break;
    }
  }
  return null;
}

function read() {
  const player = controls();
  if (!player) return null;
  const metadata = navigator.mediaSession?.metadata;
  const title = metadata?.title?.trim() || "";
  const artist = metadata?.artist?.trim() || "";
  const playing = /пауза|приостановить|pause/i.test(label(player.toggle))
    || Array.from(document.querySelectorAll("audio")).some(audio => !audio.paused && !audio.ended);
  return { title: title.slice(0, 512), artist: artist.slice(0, 512), playing };
}

browser.runtime.onMessage.addListener(({ action }) => {
  if (action === "read") return Promise.resolve(read());
  if (!Object.hasOwn(labels, action)) return undefined;
  const button = controls()?.[action];
  if (!button || button.disabled || button.getAttribute("aria-disabled") === "true") {
    return Promise.resolve(false);
  }
  button.click();
  return Promise.resolve(true);
});
