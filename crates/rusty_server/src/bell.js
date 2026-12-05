// Cloche de notifications des vues web Rusty Suite (rusty_server::notify).
// Lit /api/notifications toutes les 20 s ; pastille rouge = non lues ; petite animation de
// 5 s quand une nouvelle notification arrive ; clic : liste ; clic droit : menu (tout
// marquer lu, réglages). Aucun texte n'est interprété comme du HTML.
(function () {
  "use strict";
  var root = document.querySelector(".rs-bell");
  if (!root) return;
  var btn = root.querySelector(".rs-bell-btn");
  var badge = root.querySelector(".rs-bell-badge");
  var panel = root.querySelector(".rs-bell-panel");
  var menu = root.querySelector(".rs-bell-menu");
  var list = root.querySelector(".rs-bell-list");
  var empty = root.querySelector(".rs-bell-empty");
  var meta = document.querySelector('meta[name="csrf"]');
  var csrf = meta ? meta.getAttribute("content") : "";
  var lastTop = null;

  function post(body) {
    return fetch("/api/notifications/read", {
      method: "POST",
      headers: { "Content-Type": "application/json", "X-CSRF": csrf },
      credentials: "same-origin",
      body: JSON.stringify(body)
    }).then(load);
  }

  function when(at) {
    try { return new Date(at * 1000).toLocaleString(); } catch (e) { return ""; }
  }

  function render(feed) {
    var n = feed.unread || 0;
    badge.hidden = n === 0;
    badge.textContent = n > 99 ? "99+" : String(n);
    var top = feed.items.length ? feed.items[0].id : 0;
    // Nouvelle notification depuis la dernière lecture : la cloche s'anime 5 s.
    if (lastTop !== null && top > lastTop && n > 0) {
      btn.classList.remove("rs-bell-ring");
      void btn.offsetWidth;
      btn.classList.add("rs-bell-ring");
      setTimeout(function () { btn.classList.remove("rs-bell-ring"); }, 5000);
    }
    lastTop = top;
    list.textContent = "";
    feed.items.forEach(function (item) {
      var li = document.createElement("li");
      if (!item.read) li.className = "rs-unread";
      var text = document.createElement(item.link ? "a" : "span");
      if (item.link) text.href = item.link;
      text.textContent = item.text;
      var time = document.createElement("small");
      time.textContent = when(item.at);
      li.appendChild(text);
      li.appendChild(time);
      li.addEventListener("click", function () { if (!item.read) post({ id: item.id }); });
      list.appendChild(li);
    });
    empty.hidden = feed.items.length > 0;
  }

  function load() {
    return fetch("/api/notifications", { credentials: "same-origin" })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (f) { if (f) render(f); })
      .catch(function () {});
  }

  function closeAll() { panel.hidden = true; menu.hidden = true; }

  btn.addEventListener("click", function (e) {
    e.stopPropagation();
    menu.hidden = true;
    panel.hidden = !panel.hidden;
  });
  btn.addEventListener("contextmenu", function (e) {
    e.preventDefault();
    e.stopPropagation();
    panel.hidden = true;
    menu.hidden = !menu.hidden;
  });
  root.querySelectorAll(".rs-bell-all").forEach(function (b) {
    b.addEventListener("click", function (e) { e.stopPropagation(); post({ all: true }); closeAll(); });
  });
  panel.addEventListener("click", function (e) { e.stopPropagation(); });
  document.addEventListener("click", closeAll);
  document.addEventListener("keydown", function (e) { if (e.key === "Escape") closeAll(); });

  load();
  setInterval(load, 20000);
})();
