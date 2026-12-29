/* TDSF Terminal Agent — brand site behaviour
   ----------------------------------------------------------------------------
   1. Language: auto-selected from the system language before first paint (inline
      script in <head>), switchable with the EN / 中文 buttons, remembered in
      localStorage ("tdsf.site.lang"). ?lang=en|zh overrides without persisting.
   2. Copy/meta updates: document title, description, image alt text, aria labels.
   3. Demo video: poster-first, click to load and play.
   No frameworks, no external requests.
   -------------------------------------------------------------------------- */

(function () {
  "use strict";

  var root = document.documentElement;
  var TITLES = {
    en: "TDSF Terminal Agent — The AI works in your real terminal",
    zh: "TDSF Terminal Agent — 看得见的 AI 终端"
  };
  var DESCS = {
    en: "TDSF Terminal Agent — the visible AI terminal for Linux operations and hands-on learning. Visible execution, trusted approvals, observable sessions, one integrated workspace.",
    zh: "TDSF Terminal Agent — 面向 Linux 学习者与运维工程师的「看得见的 AI 终端」。执行可见、审批可信、会话可观测、工作区一体化。"
  };
  var langButtons = Array.prototype.slice.call(document.querySelectorAll("[data-set-lang]"));

  function currentLang() {
    return root.getAttribute("data-lang") === "zh" ? "zh" : "en";
  }

  function applyLanguage(lang) {
    document.title = TITLES[lang];
    var desc = document.querySelector('meta[name="description"]');
    if (desc) desc.setAttribute("content", DESCS[lang]);

    langButtons.forEach(function (button) {
      button.setAttribute("aria-pressed", String(button.getAttribute("data-set-lang") === lang));
    });

    var images = document.querySelectorAll("img[data-alt-" + lang + "]");
    Array.prototype.forEach.call(images, function (img) {
      var alt = img.getAttribute("data-alt-" + lang);
      if (alt) img.setAttribute("alt", alt);
    });

    var poster = document.getElementById("demo-poster");
    if (poster) poster.setAttribute("aria-label", lang === "zh" ? "播放演示视频" : "Play demo video");

    var qr = document.querySelector(".qr");
    if (qr) qr.setAttribute("aria-label", lang === "zh" ? "放大查看 QQ 群二维码" : "Open the QQ group QR code");
  }

  function setLanguage(lang, persist) {
    if (lang !== "zh" && lang !== "en") return;
    root.setAttribute("data-lang", lang);
    root.setAttribute("lang", lang === "zh" ? "zh-CN" : "en");
    if (persist !== false) {
      try {
        localStorage.setItem("tdsf.site.lang", lang);
      } catch (err) {
        /* storage may be blocked; the switch still works for this page view */
      }
    }
    applyLanguage(lang);
  }

  langButtons.forEach(function (button) {
    button.addEventListener("click", function () {
      setLanguage(button.getAttribute("data-set-lang"), true);
    });
  });

  applyLanguage(currentLang());

  /* ------------------------------------------------------------ video --- */

  var video = document.getElementById("demo-video");
  var posterButton = document.getElementById("demo-poster");

  if (video && posterButton) {
    posterButton.addEventListener("click", function () {
      posterButton.hidden = true;
      video.hidden = false;
      try {
        video.load();
      } catch (err) {
        /* fall through to play(); the error listener restores the poster */
      }
      var played = video.play();
      if (played && typeof played.catch === "function") {
        played.catch(function () {
          /* autoplay blocked: native controls remain available */
        });
      }
    });

    video.addEventListener("error", function () {
      video.hidden = true;
      posterButton.hidden = false;
    });
  }

  /* ------------------------------------------------------------- year --- */

  var year = String(new Date().getFullYear());
  ["year", "year-zh"].forEach(function (id) {
    var el = document.getElementById(id);
    if (el) el.textContent = year;
  });
})();
