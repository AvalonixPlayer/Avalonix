function html(text: string): string {
  return `<div id="notify">
    <h4>${text}</h4>
</div>`;};

export function sendNotify(text: string) {
  const remove = document.getElementById("notify");
  remove?.remove();
  document.body.insertAdjacentHTML("beforeend", html(text));
  let notify = document.getElementById("notify");
  setTimeout(() => {
    notify?.remove();
  }, 1500);

  notify?.animate([
    { opacity: 1},
    { opacity: 0}
  ], {
    duration: 1500,
    easing: 'ease-in-out',
    fill: 'forwards'
  });
}
