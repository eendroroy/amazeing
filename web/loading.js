// Trunk calls this as it loads the app (`data-initializer` in index.html). The app takes the loading screen away itself,
// at its first frame.
export default function () {
  const loading = document.getElementById("loading");
  return {
    onStart() {},
    // Trunk's total is the size before `wasm-opt`, so the line ends with a jump.
    onProgress({ current, total }) {
      loading.querySelector("progress").value = Math.min(current / total, 1);
    },
    onComplete() {},
    onSuccess() {},
    onFailure(error) {
      console.error(error);
      loading.className = "failed";
      loading.querySelector("p").textContent =
        "Amazeing could not be loaded. Reload the page, or try a newer browser.";
    },
  };
}
