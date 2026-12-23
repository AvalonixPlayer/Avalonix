export async function initSliders() {
  let sliders = document.querySelectorAll('input[type=range]');
  sliders.forEach(async (e) => {
    let slider = e as HTMLInputElement;
    updateSlider(slider);
    e.addEventListener("input", async () => {
      updateSlider(slider);
    })
  });
}

export function updateSlider(slider: HTMLInputElement) {
  const min = Number(slider.min) || 0;
  const max = Number(slider.max) || 100;
  const val = Number(slider.value);

  const percent = ((val - min) / (max - min)) * 100;
  slider.style.setProperty("--value", `${percent}%`);
}
