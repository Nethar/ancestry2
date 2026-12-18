// Nápověda: zvětšení obrázku po kliknutí a zvýraznění právě čtené kapitoly v obsahu.
(function () {
  function close(box, from) {
    box.remove();
    document.removeEventListener("keydown", box._key);
    if (from) from.focus();
  }
  document.querySelectorAll(".fig a").forEach(function (a) {
    a.addEventListener("click", function (e) {
      e.preventDefault();
      var img = a.querySelector("img");
      var box = document.createElement("div");
      box.className = "zoom";
      box.setAttribute("role", "dialog");
      box.setAttribute("aria-label", img.alt);
      var big = document.createElement("img");
      big.src = a.getAttribute("href");
      big.alt = img.alt;
      var x = document.createElement("button");
      x.type = "button";
      x.textContent = "×";
      x.setAttribute("aria-label", "Zavřít");
      box.appendChild(big);
      box.appendChild(x);
      box.addEventListener("click", function () { close(box, a); });
      box._key = function (k) { if (k.key === "Escape") close(box, a); };
      document.addEventListener("keydown", box._key);
      document.body.appendChild(box);
      x.focus();
    });
  });

  var links = {};
  document.querySelectorAll(".help aside a").forEach(function (a) {
    links[a.getAttribute("href").slice(1)] = a;
  });
  var heads = Array.prototype.filter.call(document.querySelectorAll(".help article h2[id]"), function (h) { return links[h.id]; });
  function mark() {
    var current = heads[0];
    heads.forEach(function (h) { if (h.getBoundingClientRect().top < 140) current = h; });
    Object.keys(links).forEach(function (id) { links[id].classList.toggle("on", current && id === current.id); });
  }
  if (heads.length) {
    window.addEventListener("scroll", mark, { passive: true });
    mark();
  }
})();
