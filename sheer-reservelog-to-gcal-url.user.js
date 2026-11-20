// ==UserScript==
// @name         SHEER reservlog -> Google Calendar (URL)
// @namespace    https://ngtkana.local/
// @version      2.0.0
// @description  Add buttons to SHEER reservlog and open Google Calendar TEMPLATE URLs (no OAuth)
// @match        https://reservations-sheer.jp/user/reservelog.php*
// @grant        none
// @downloadURL  https://raw.githubusercontent.com/ngtkana/tampermonkey-scripts/main/sheer-reservelog-to-gcal-url.user.js
// @updateURL    https://raw.githubusercontent.com/ngtkana/tampermonkey-scripts/main/sheer-reservelog-to-gcal-url.user.js
// ==/UserScript==

(() => {
  const DURATION_MIN = 45;
  const STATES = { 予約完了: "scheduled", レッスン済: "done", キャンセル: "cancelled" };

  const cell = (tr, label) => tr.querySelector(`td[data-label="${label}"]`)?.textContent.replace(/\s+/g, " ").trim() ?? "";

  const gcalDate = (d) => d.toISOString().replace(/[-:]|\.\d{3}/g, "");

  function parseRow(tr) {
    // 例: "2026-11-21(土)<br>15:00〜"。曜日が日付と時刻の間に挟まる
    const m = cell(tr, "予約日時").match(/(\d{4})-(\d{2})-(\d{2}).*?(\d{2}):(\d{2})/);
    if (!m) return null;
    const [Y, M, D, hh, mm] = m.slice(1).map(Number);
    const status = tr.querySelector(".status")?.textContent.trim() ?? "";
    return {
      rv00: tr.id.replace(/^reserve-/, ""),
      start: new Date(Y, M - 1, D, hh, mm),
      studio: cell(tr, "スタジオ"),
      lesson: cell(tr, "レッスン"),
      teacher: cell(tr, "講師"),
      state: Object.entries(STATES).find(([k]) => status.startsWith(k))?.[1] ?? "unknown",
    };
  }

  function templateUrl(r) {
    const end = new Date(r.start.getTime() + DURATION_MIN * 60_000);
    const url = new URL("https://calendar.google.com/calendar/render");
    url.searchParams.set("action", "TEMPLATE");
    url.searchParams.set("text", `SHEER ${r.studio} ${r.lesson} ${r.teacher}`);
    url.searchParams.set("dates", `${gcalDate(r.start)}/${gcalDate(end)}`);
    url.searchParams.set(
      "details",
      [`studio=${r.studio}`, `lesson=${r.lesson}`, `teacher=${r.teacher}`, `sheer_rv00=${r.rv00}`].join("\n"),
    );
    return url.toString();
  }

  function install() {
    for (const tr of document.querySelectorAll('tr[id^="reserve-"]:not([data-gcal])')) {
      tr.dataset.gcal = "";
      const r = parseRow(tr);
      if (!r || (r.state !== "scheduled" && r.state !== "done")) continue;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.textContent = "Add";
      btn.style.marginLeft = "8px";
      btn.addEventListener("click", () => window.open(templateUrl(r), "_blank", "noopener,noreferrer"));
      tr.querySelector('td[data-label="状態"]')?.appendChild(btn);
    }
  }

  install();
  // jscroll の無限スクロールで行が後から足される
  new MutationObserver(install).observe(document.body, { childList: true, subtree: true });
})();
