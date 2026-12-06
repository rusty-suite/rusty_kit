// Image de profil de l'espace compte (rusty_server::profile) : glisser-déposer une image sur la
// zone, ou bouton « Choisir une image » ; la zone change d'aspect quand un fichier est glissé
// au-dessus ; l'image est envoyée tout de suite et remplacée sur la page, sans recharger.
(function () {
  "use strict";
  var zone = document.querySelector(".rs-avatar-drop");
  if (!zone) return;
  var input = zone.querySelector("input[type=file]");
  var pick = zone.querySelector(".rs-avatar-pick");
  var img = zone.querySelector(".rs-avatar-img");
  var msg = zone.querySelector(".rs-avatar-msg");
  var url = zone.getAttribute("data-upload");
  var csrf = zone.getAttribute("data-csrf");
  var depth = 0;

  function say(text, bad) {
    msg.textContent = text;
    msg.classList.toggle("bad", !!bad);
  }

  function send(file) {
    if (!file) return;
    if (!/^image\/(png|jpeg|webp)$/.test(file.type)) { say(zone.getAttribute("data-err-type"), true); return; }
    if (file.size > 512 * 1024) { say(zone.getAttribute("data-err-size"), true); return; }
    var body = new FormData();
    body.append("csrf", csrf);
    body.append("image", file, file.name);
    zone.classList.add("busy");
    fetch(url, { method: "POST", body: body, credentials: "same-origin" })
      .then(function (r) {
        // Le serveur répond par une redirection vers la page du compte (ok=1 / err=…).
        if (!r.ok || /err=/.test(r.url)) throw new Error("refus");
        // Nouvelle image tout de suite (adresse changée : pas d'ancienne image en cache).
        var src = zone.getAttribute("data-image") + "?v=" + Date.now();
        img.src = src;
        img.hidden = false;
        document.querySelectorAll("img.avatar").forEach(function (a) { a.src = src; });
        say(zone.getAttribute("data-ok"), false);
      })
      .catch(function () { say(zone.getAttribute("data-err-type"), true); })
      .then(function () { zone.classList.remove("busy"); });
  }

  pick.addEventListener("click", function () { input.click(); });
  input.addEventListener("change", function () { send(input.files[0]); input.value = ""; });
  // Fichier glissé au-dessus de la page : la zone le montre (compteur : les entrées / sorties
  // des éléments enfants se répètent).
  document.addEventListener("dragenter", function (e) {
    if (e.dataTransfer && Array.prototype.indexOf.call(e.dataTransfer.types, "Files") >= 0) {
      depth++;
      zone.classList.add("drag");
    }
  });
  document.addEventListener("dragleave", function () {
    depth = Math.max(0, depth - 1);
    if (depth === 0) zone.classList.remove("drag", "over");
  });
  document.addEventListener("drop", function () { depth = 0; zone.classList.remove("drag", "over"); });
  zone.addEventListener("dragover", function (e) { e.preventDefault(); zone.classList.add("over"); });
  zone.addEventListener("dragleave", function () { zone.classList.remove("over"); });
  zone.addEventListener("drop", function (e) {
    e.preventDefault();
    send(e.dataTransfer && e.dataTransfer.files[0]);
  });
  // Ailleurs sur la page, un fichier lâché ne doit pas ouvrir l'image dans l'onglet.
  document.addEventListener("dragover", function (e) { e.preventDefault(); });
  document.addEventListener("drop", function (e) { if (!zone.contains(e.target)) e.preventDefault(); });
})();
