// Applies the saved theme before first paint. External file so the CSP needs no inline script.
try {
  var t = localStorage.getItem("aegis-theme");
  var dark = t ? t === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
  document.documentElement.classList.toggle("dark", dark);
} catch (e) {}
