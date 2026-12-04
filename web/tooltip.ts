const SHOW_DELAY = 420;
const GAP = 8;
const EDGE = 6;

let tip: HTMLElement | null = null;
let timer: ReturnType<typeof setTimeout> | undefined;
let current: HTMLElement | null = null;

function element() {
  if (tip && tip.isConnected) return tip;
  tip = document.createElement('div');
  tip.className = 'drift-tip';
  tip.setAttribute('aria-hidden', 'true');
  document.body.appendChild(tip);
  return tip;
}

function place() {
  if (!current) return;
  const el = element();
  const anchor = current.getBoundingClientRect();
  const width = el.offsetWidth;
  const height = el.offsetHeight;
  let x = anchor.left + anchor.width / 2 - width / 2;
  let y = anchor.top - height - GAP;
  const below = y < EDGE;
  if (below) y = anchor.bottom + GAP;
  x = Math.min(Math.max(EDGE, x), Math.max(EDGE, window.innerWidth - width - EDGE));
  el.dataset.side = below ? 'below' : 'above';
  el.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`;
}

function reveal() {
  timer = undefined;
  if (!current) return;
  const el = element();
  place();
  el.classList.add('drift-tip-open');
}

function hide() {
  clearTimeout(timer);
  timer = undefined;
  current = null;
  if (tip) tip.classList.remove('drift-tip-open');
}

function queue(anchor: HTMLElement, text: unknown, immediate: boolean) {
  const label = typeof text === 'string' ? text.trim() : '';
  if (!label) {
    hide();
    return;
  }
  const el = element();
  el.textContent = label;
  current = anchor;
  clearTimeout(timer);
  if (immediate) reveal();
  else timer = setTimeout(reveal, SHOW_DELAY);
}

/**
 * Svelte action: shows the app's own tooltip instead of the native title bubble.
 * `use:tooltip={'Open settings'}`
 */
export function tooltip(target: HTMLElement, text?: string) {
  let value = text;

  const enter = (event: PointerEvent) => {
    if (event.pointerType === 'touch') return;
    if (current && current !== target) hide();
    queue(target, value, false);
  };
  const leave = () => {
    if (current === target) hide();
  };
  const focus = () => {
    if (target.matches(':focus-visible')) queue(target, value, true);
  };

  target.addEventListener('pointerenter', enter);
  target.addEventListener('pointerleave', leave);
  target.addEventListener('pointerdown', leave);
  target.addEventListener('focus', focus);
  target.addEventListener('blur', leave);
  target.addEventListener('contextmenu', leave);

  return {
    update(next?: string) {
      value = next;
      if (current === target) queue(target, value, true);
    },
    destroy() {
      target.removeEventListener('pointerenter', enter);
      target.removeEventListener('pointerleave', leave);
      target.removeEventListener('pointerdown', leave);
      target.removeEventListener('focus', focus);
      target.removeEventListener('blur', leave);
      target.removeEventListener('contextmenu', leave);
      if (current === target) hide();
    },
  };
}

if (typeof document !== 'undefined') {
  document.addEventListener('pointerdown', () => hide(), true);
  document.addEventListener('scroll', () => hide(), true);
  window.addEventListener('resize', () => hide());
  window.addEventListener('blur', () => hide());
}
