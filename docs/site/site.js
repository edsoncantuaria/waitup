// Plays the terminal lines in order and reveals sections on scroll.
(() => {
  const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const lines = [...document.querySelectorAll("#term .l")];
  const bar = document.getElementById("bar");
  const delays = [0, 350, 350, 1000, 1000, 1000, 400];

  function play() {
    if (reduced) return;
    bar.classList.add("go");
    let at = 0;
    lines.forEach((line, i) => {
      at += delays[i] ?? 400;
      setTimeout(() => line.classList.add("on"), at);
    });
  }

  if (reduced) lines.forEach((line) => line.classList.add("on"));

  const observer = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (entry.isIntersecting) {
        entry.target.classList.add("on");
        observer.unobserve(entry.target);
      }
    }
  }, { threshold: 0.2 });
  document.querySelectorAll(".reveal").forEach((el) => observer.observe(el));

  play();
})();
