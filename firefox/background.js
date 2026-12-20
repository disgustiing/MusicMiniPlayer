const host = "musicminiplayer_yandex";
let port;
let selectedTab;
let busy = false;

function sendState(state) {
  if (!port) {
    port = browser.runtime.connectNative(host);
    const connection = port;
    connection.onDisconnect.addListener(() => {
      if (port === connection) port = undefined;
    });
    connection.onMessage.addListener(({ commands }) => {
      for (const { tab, action } of commands ?? []) {
        if (tab === selectedTab) {
          browser.tabs.sendMessage(tab, { action }).catch(() => {});
        }
      }
    });
  }
  port.postMessage({ state });
}

async function refresh() {
  if (busy) return;
  busy = true;
  try {
    const tabs = await browser.tabs.query({ url: "https://music.yandex.ru/*" });
    const sources = (await Promise.all(tabs.map(async ({ id }) => {
      const state = await browser.tabs.sendMessage(id, { action: "read" }).catch(() => null);
      return state ? { ...state, tab: id } : null;
    }))).filter(Boolean);
    const source = sources.find(item => item.tab === selectedTab)
      ?? sources.find(item => item.playing) ?? sources[0];
    selectedTab = source?.tab;
    if (source || port) sendState(source ?? null);
  } finally {
    busy = false;
  }
}

setInterval(() => refresh().catch(console.warn), 650);
