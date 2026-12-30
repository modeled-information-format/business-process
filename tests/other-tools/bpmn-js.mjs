// Opens BPMN in bpmn-js, an editor for browsers, and saves it again as a person would.
// jsdom takes the place of the browser. It cannot measure or draw, so these few functions stand in. They
// change where a label is put, and not which elements there are.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { JSDOM, VirtualConsole } from 'jsdom';

const code = readFileSync(createRequire(import.meta.url).resolve('bpmn-js/dist/bpmn-modeler.production.min.js'), 'utf8');

const same = () => ({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0, inverse: same, multiply: same, translate: same, scale: same });

function transforms() {
  let all = [];
  return {
    get numberOfItems() { return all.length; },
    clear() { all = []; },
    initialize(one) { all = [one]; },
    appendItem(one) { all.push(one); },
    getItem: (place) => all[place],
    consolidate: () => all[0] ?? null,
    createSVGTransformFromMatrix: (matrix) => ({ matrix }),
  };
}

function browser() {
  const { window } = new JSDOM('<!doctype html><div id="drawing"></div>', { runScripts: 'outside-only', virtualConsole: new VirtualConsole() });
  const known = new WeakMap();
  const element = window.SVGElement.prototype;
  Object.assign(element, {
    getBBox: () => ({ x: 0, y: 0, width: 100, height: 100 }),
    getCTM: same,
    getScreenCTM: same,
    getComputedTextLength: () => 0,
  });
  Object.defineProperty(element, 'transform', {
    get() {
      if (!known.has(this)) known.set(this, { baseVal: transforms() });
      return known.get(this);
    },
  });
  Object.assign(window.SVGSVGElement.prototype, {
    createSVGMatrix: same,
    createSVGTransform: () => ({ matrix: same(), setMatrix(matrix) { this.matrix = matrix; }, setTranslate() {}, setRotate() {}, setScale() {} }),
    createSVGTransformFromMatrix: (matrix) => ({ matrix }),
  });
  window.HTMLCanvasElement.prototype.getContext = () => ({ measureText: (text) => ({ width: text.length * 6 }) });
  window.SVGMatrix = class {};
  window.structuredClone = structuredClone;
  window.CSS ??= { escape: (text) => text };
  window.eval(code);
  return window;
}

/** What the editor warns of, the elements that it draws, and the file that it saves. */
export async function edited(text) {
  const window = browser();
  const editor = new window.BpmnJS({ container: window.document.getElementById('drawing') });
  const { warnings } = await editor.importXML(text);
  const elements = editor.get('elementRegistry').getAll();
  const { xml } = await editor.saveXML({ format: true });
  const found = {
    warnings: warnings.map((one) => one.message),
    drawn: elements.filter((one) => one.type !== 'label').map((one) => one.id),
    saved: xml,
  };
  editor.destroy();
  window.close();
  return found;
}
