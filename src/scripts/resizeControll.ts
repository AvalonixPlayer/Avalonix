export async function resize() {
  const queueControlGrid = document.getElementById("queue-control-grid") as HTMLElement;
  const trackPrew = document.getElementById("track-preview-in-queue-control") as HTMLElement;
  window.addEventListener("resize", async () => {
    let x = window.innerWidth;
    if (x >= 800) {
      trackPrew.style.setProperty("--active-secondary-in-queue-controll", "1");
      trackPrew.style.setProperty("--j", "center");
      queueControlGrid.style.setProperty("--active-secondary-in-queue-controll", "1");
    }
    else {
      trackPrew.style.setProperty("--active-secondary-in-queue-controll", "0");
      trackPrew.style.setProperty("--j", "none");
      queueControlGrid.style.setProperty("--active-secondary-in-queue-controll", "0");
    }
  })
}
