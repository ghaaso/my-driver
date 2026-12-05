// Fixture tests for count-tokens.mjs. Fixtures are written to a temporary folder; no real transcripts are read.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { countRow, parseList, FIELDS, PREFERRED_PROJECT } from './count-tokens.mjs';

const U1 = '11111111-1111-4111-8111-111111111111';
const U2 = '22222222-2222-4222-8222-222222222222';
const MISSING = '33333333-3333-4333-8333-333333333333';

function makeRoot() {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'count-tokens-test-'));
  fs.mkdirSync(path.join(root, PREFERRED_PROJECT), { recursive: true });
  return root;
}

const asst = (id, usage) => JSON.stringify({ type: 'assistant', message: { id, usage } });
const full = (a, b, c, d) => ({
  input_tokens: a,
  cache_creation_input_tokens: b,
  cache_read_input_tokens: c,
  output_tokens: d,
});

test('duplicate message ids are counted once, also across main and subagent files', () => {
  const root = makeRoot();
  const dir = path.join(root, PREFERRED_PROJECT);
  fs.writeFileSync(
    path.join(dir, `${U1}.jsonl`),
    [
      asst('msg_a', full(10, 20, 30, 40)),
      asst('msg_a', full(10, 20, 30, 40)), // second content block, same id
      asst('msg_b', full(1, 1, 1, 1)),
    ].join('\n'),
  );
  fs.mkdirSync(path.join(dir, U1, 'subagents'), { recursive: true });
  fs.writeFileSync(
    path.join(dir, U1, 'subagents', 'agent-x.jsonl'),
    [asst('msg_a', full(10, 20, 30, 40)), asst('msg_c', full(100, 100, 100, 100))].join('\n'),
  );
  const r = countRow({ name: '01 dup', ids: [U1] }, root);
  assert.equal(r.tokens, 100 + 4 + 400); // msg_a once (100), msg_b (4), msg_c (400)
  assert.equal(r.distinctIds, 3);
  assert.equal(r.filesCounted, 2);
});

test('the four usage fields are summed', () => {
  assert.deepEqual(FIELDS, [
    'input_tokens',
    'cache_creation_input_tokens',
    'cache_read_input_tokens',
    'output_tokens',
  ]);
  const root = makeRoot();
  fs.writeFileSync(path.join(root, PREFERRED_PROJECT, `${U1}.jsonl`), asst('msg_s', full(1, 2, 3, 4)));
  assert.equal(countRow({ name: '02 sum', ids: [U1] }, root).tokens, 10);
});

test('a missing usage field counts as 0 and is reported in the notes', () => {
  const root = makeRoot();
  fs.writeFileSync(
    path.join(root, PREFERRED_PROJECT, `${MISSING}.jsonl`),
    asst('msg_m', { input_tokens: 5, output_tokens: 5 }),
  );
  const r = countRow({ name: '03 missing', ids: [MISSING] }, root);
  assert.equal(r.tokens, 10);
  assert.equal(r.counted, true);
  assert.ok(r.notes.some((n) => n.includes('2 missing usage field(s) counted as 0')), r.notes.join(' | '));
});

test('an unparseable line is skipped, counted and reported; non-assistant lines are ignored', () => {
  const root = makeRoot();
  fs.writeFileSync(
    path.join(root, PREFERRED_PROJECT, `${U2}.jsonl`),
    [
      '{"type":"api-request","message":{"id":"msg_x","usage":{"input_tokens":999}}}',
      '{this is not json',
      asst('msg_ok', full(2, 2, 2, 2)),
    ].join('\n'),
  );
  const r = countRow({ name: '04 bad', ids: [U2] }, root);
  assert.equal(r.tokens, 8);
  assert.ok(r.notes.some((n) => n.startsWith('04 bad: 1 unparseable line(s) skipped and counted')), r.notes.join(' | '));
});

test('a missing transcript is reported as not counted', () => {
  const root = makeRoot();
  const r = countRow({ name: '05 gone', ids: ['44444444-4444-4444-8444-444444444444'] }, root);
  assert.equal(r.counted, false);
  assert.equal(r.idResults[0].reason, 'transcript not found');
  assert.equal(r.tokens, 0);
});

test('local_ prefix is stripped before the lookup, and the list parser keeps names and ids apart', () => {
  const root = makeRoot();
  fs.writeFileSync(path.join(root, PREFERRED_PROJECT, `${U1}.jsonl`), asst('msg_l', full(1, 1, 1, 1)));
  const r = countRow({ name: '06 local', ids: [`local_${U1}`] }, root);
  assert.equal(r.counted, true);
  assert.equal(r.tokens, 4);
  const rows = parseList(`06 orch-doc-review (running: snapshot) local_${U1} ${U2}\n07 (not started) -\n`);
  assert.deepEqual(rows[0], { name: '06 orch-doc-review (running: snapshot)', ids: [`local_${U1}`, U2] });
  assert.deepEqual(rows[1], { name: '07 (not started)', ids: ['-'] });
});
