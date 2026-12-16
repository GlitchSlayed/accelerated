// All game content is local to this preview. No remote asset or room services.
const gate = document.querySelector('#gate');
const button = document.querySelector('#launch');
const note = document.querySelector('#status');
const game = document.querySelector('#accelerated');
const fail = (reason) => {
  gate.hidden = false;
  note.textContent = reason;
  button.disabled = false;
  button.textContent = 'RELOAD';
  button.onclick = () => location.reload();
};
const onReady = new MutationObserver(() => {
  if (game.dataset.ready !== 'true') return;
  onReady.disconnect();
  gate.hidden = true;
  game.focus();
});
onReady.observe(game, {attributes: true, attributeFilter: ['data-ready']});
window.addEventListener('keydown', (event) => {
  if (gate.hidden && ['F1', 'F3', 'Tab', 'Space'].includes(event.code)) event.preventDefault();
});
game.addEventListener('contextmenu', (event) => event.preventDefault());
if (!window.isSecureContext || !navigator.gpu) {
  fail('Open this folder through localhost or HTTPS in a desktop browser with WebGPU enabled. For example, run python3 -m http.server 8000 --bind 127.0.0.1 and visit http://127.0.0.1:8000.');
} else {
  button.onclick = async () => {
    button.disabled = true;
    button.textContent = 'LOADING';
    note.textContent = 'Checking the graphics adapter…';
    try {
      const adapter = await navigator.gpu.requestAdapter();
      if (!adapter) return fail('No WebGPU adapter was available. Check hardware acceleration or use a native desktop build.');
      note.textContent = 'Loading the court. Building the first set of materials may take a moment.';
      const { default: init } = await import('./accelerated.js');
      await init();
    } catch (error) {
      // Some versions of winit use a JS exception to hand off their event loop.
      if (String(error).includes('Using exceptions for control flow')) return;
      console.error(error);
      fail('The game could not start. Verify the extracted files, serve them together from localhost or HTTPS and check that WebGPU is available.');
    }
  };
}
