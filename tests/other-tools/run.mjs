// Lets other tools read what we write. Takes one JSON object from the standard input, and answers with one.
//   {"bpmn": [text, ...]}              what bpmn-moddle, the reader of bpmn-js, finds in each file
//   {"edited": [text, ...]}            what bpmn-js draws of each file, and the file that it saves
//   {"feel": [[name, cell, value], ...]}  whether feelin finds that the value of the input meets the cell
//   {"conditions": [[text, inputs], ...]} what feelin gives for the condition of a flow
// A date is written as {"date": "2026-12-29"}.
import { readFileSync } from 'node:fs';
import { BpmnModdle } from 'bpmn-moddle';
import { evaluate, unaryTest } from 'feelin';
import { edited } from './bpmn-js.mjs';

const asked = JSON.parse(readFileSync(0, 'utf8'));
const value = (given) => (given?.date ? evaluate(`date("${given.date}")`).value : given);

/** The answer of the engine. A warning means that it could not read or decide it. */
function told({ value: found, warnings }) {
  return warnings.length ? warnings.map((one) => one.message).join('; ') : found;
}

async function opened(text) {
  const { rootElement, warnings } = await new BpmnModdle().fromXML(text);
  const [diagram] = rootElement.diagrams;
  return {
    warnings: warnings.map((one) => one.message),
    drawn: diagram.plane.planeElement.map((one) => one.bpmnElement.id),
  };
}

const answers = {
  bpmn: await Promise.all((asked.bpmn ?? []).map(opened)),
  edited: await Promise.all((asked.edited ?? []).map(edited)),
  feel: (asked.feel ?? []).map(([name, cell, given]) => {
    const input = evaluate(name, { [name]: value(given) });
    return input.warnings.length ? told(input) : told(unaryTest(cell, { '?': input.value }));
  }),
  conditions: (asked.conditions ?? []).map(([text, inputs]) => {
    const all = Object.entries(inputs).map(([name, given]) => [name, value(given)]);
    return told(evaluate(text, Object.fromEntries(all)));
  }),
};
process.stdout.write(JSON.stringify(answers));
