import { describe, expect, it } from 'vitest';
import { fixture } from './fixture';
import { MAX_BYTES, observedCalls, parseBundle, scanDepth, validateBundle } from '../src/model';
import { callDiagram, decodeLabelEntities, decodeLabelTextParts, label, MAX_CALLS, validateDiagram } from '../src/diagram';
import { compareEntities, displayLabel, humanize, relatedCallable, searchText, secondaryLabel } from '../src/presentation';

const encode = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));

describe('derived presentation', () => {
  it.each([
    ['get_by_name', 'Get by name'], ['getByName', 'Get by name'], ['HTTPServer', 'HTTP server'],
    ['getHTTPResponse', 'Get HTTP response'], ['parseXML', 'Parse XML']
  ])('humanizes %s without losing acronyms', (input, expected) => expect(humanize(input)).toBe(expected));

  it('uses exact declared method and route, including legitimate path converters', () => {
    const entity = fixture().entities.find(entity => entity.kind === 'api')!;
    entity.name = 'unhelpful producer label [path fragment] sample.Inventory.lookup';
    entity.symbol = 'sample.Inventory.register.get_by_key';
    entity.httpMethod = 'get'; entity.routePath = '/records/{key:path}';
    const before = JSON.stringify(entity);
    expect(displayLabel(entity)).toBe('get /records/{key:path}');
    expect(secondaryLabel(entity)).toBe('Get by key / sample.py');
    expect(JSON.stringify(entity)).toBe(before);
  });

  it.each([
    [null, '/records', 'Unknown method /records'],
    ['POST', null, 'POST Dynamic path'],
    ['GET', '', 'GET (empty path)'],
    [null, null, 'Unknown method Dynamic path']
  ])('preserves unknown route metadata (%s, %s)', (httpMethod, routePath, expected) => {
    const entity = fixture().entities.find(entity => entity.kind === 'api')!;
    expect(displayLabel({ ...entity, httpMethod, routePath })).toBe(expected);
  });

  it('uses proven owner chains, never class-looking parts of a symbol', () => {
    const bundle = fixture();
    const api = bundle.entities.find(entity => entity.id === 'api')!;
    const fn = bundle.entities.find(entity => entity.id === 'fn')!;
    api.symbol = 'sample.PretendType.nested.get_record';
    fn.ownerId = 'class0';
    expect(secondaryLabel(api, bundle.entities)).toBe('Get record / Alpha');
    fn.ownerId = null;
    expect(secondaryLabel(api, bundle.entities)).toBe('Get record / sample.py');
    fn.ownerId = 'api';
    expect(secondaryLabel(api, bundle.entities)).toBe('Get record / sample.py');
  });

  it('only bridges uniquely matched callable fact IDs', () => {
    const bundle = fixture();
    const api = bundle.entities.find(entity => entity.id === 'api')!;
    const fn = bundle.entities.find(entity => entity.id === 'fn')!;
    expect(relatedCallable(api, bundle.entities)).toBe(fn);
    bundle.entities.push({ ...fn, id: 'different-callable' });
    expect(relatedCallable(api, bundle.entities)).toBeUndefined();
  });

  it('sorts naturally by label, then path, line and stable identity without changing IDs', () => {
    const base = fixture().entities[0];
    const entities = [
      { ...base, id: 'hash-a', name: 'Type10' }, { ...base, id: 'hash-z', name: 'Type2' },
      { ...base, id: 'duplicate-b', name: 'Same' }, { ...base, id: 'duplicate-a', name: 'Same' },
      { ...base, id: 'earlier-line', name: 'Same', source: { ...base.source, line: 0 } },
      { ...base, id: 'earlier-path', name: 'Same', source: { ...base.source, path: 'a.py' } }
    ];
    expect([...entities].sort(compareEntities).map(entity => entity.id)).toEqual([
      'earlier-path', 'earlier-line', 'duplicate-a', 'duplicate-b', 'hash-z', 'hash-a'
    ]);
    expect(entities[0].id).toBe('hash-a');
  });

  it('searches readable handlers, full symbols and routes', () => {
    const entity = fixture().entities.find(entity => entity.kind === 'api')!;
    entity.symbol = 'sample.Widget.get_record'; entity.routePath = '/records/{key:path}';
    for (const query of ['get record', 'sample.widget.get_record', '/records/{key:path}', 'get /records']) {
      expect(searchText(entity)).toContain(query);
    }
  });

  it('retains type names and uses module basenames with source context', () => {
    const entity = fixture().entities[0];
    expect(displayLabel({ ...entity, name: 'HTTPRecord' })).toBe('HTTPRecord');
    expect(displayLabel({ ...entity, kind: 'module', source: { ...entity.source, path: 'pkg/records.py' } })).toBe('records.py');
    expect(displayLabel({ ...entity, kind: 'callable', symbol: 'pkg.getRecord' })).toBe('Get record');
  });

  it('uses a readable diagram root, not source-candidate or producer display text', () => {
    const entity = fixture().entities.find(entity => entity.kind === 'api')!;
    entity.name = 'SOURCE CANDIDATE [path fragment] sample.Inventory.get_record';
    entity.routePath = '/records/{key:path}';
    const code = callDiagram(entity, []);
    expect(code).toContain(`root["${label('GET /records/{key:path}')}"]`);
    expect(code).not.toMatch(/SOURCE CANDIDATE|path fragment|sample.Inventory/);
    expect(() => validateDiagram(code)).not.toThrow();
  });
});

describe('local reader', () => {
  it('validates the frozen DTO and maps API observations through callable fact identity', () => {
    const bundle = parseBundle(encode(fixture()));
    expect(bundle.entities.length).toBe(38);
    expect(observedCalls(bundle, bundle.entities.find(entity => entity.id === 'api')!)).toHaveLength(2);
    expect(observedCalls(bundle, bundle.entities[0])).toHaveLength(0);
  });
  it('uses Maps safely even for prototype-shaped IDs', () => {
    const bundle = fixture();
    bundle.entities[2].id = '__proto__';
    expect(validateBundle(bundle)).toBe(bundle);
  });
  it('bounds bytes, UTF-8, syntax and string-aware nesting before parse', () => {
    expect(() => parseBundle(new Uint8Array(MAX_BYTES + 1))).toThrow(/16 MiB/);
    expect(() => parseBundle(new Uint8Array([0xc3, 0x28]))).toThrow(/UTF-8/);
    expect(() => parseBundle(new TextEncoder().encode('{broken}'))).toThrow(/JSON/);
    expect(() => scanDepth('['.repeat(65) + ']'.repeat(65))).toThrow(/64/);
    expect(() => scanDepth(JSON.stringify({ text: '[{\\"'.repeat(100) }))).not.toThrow();
    expect(() => scanDepth('{"a":1')).toThrow();
  });
  it.each<[string, (bundle: any) => void]>([
    ['unknown root fields', (bundle: any) => { bundle.url = 'https://invalid.example'; }],
    ['unknown source fields', (bundle: any) => { bundle.entities[0].source.url = 'file:///secret'; }],
    ['missing fields', (bundle: any) => { delete bundle.complete; }],
    ['unsupported enum', (bundle: any) => { bundle.entities[0].kind = 'service'; }],
    ['unsupported exporter', (bundle: any) => { bundle.exporterVersion = 'future'; }],
    ['unknown owner', (bundle: any) => { bundle.entities[0].ownerId = 'missing'; }],
    ['unknown call owner', (bundle: any) => { bundle.calls[0].ownerId = 'missing'; }],
    ['unknown relationship source', (bundle: any) => { bundle.relationships[0].sourceId = 'missing'; }],
    ['unknown relationship target', (bundle: any) => { bundle.relationships[0].targetId = 'missing'; }],
    ['unknown diagram', (bundle: any) => { bundle.entities[0].diagramIds = ['missing']; }],
    ['unknown diagram entity', (bundle: any) => { bundle.diagrams[0].entityIds = ['missing']; }],
    ['unknown file', (bundle: any) => { bundle.entities[0].source.path = 'missing.py'; }],
    ['duplicate ID', (bundle: any) => { bundle.entities[1].id = bundle.entities[0].id; }],
    ['duplicate file', (bundle: any) => { bundle.files.push(bundle.files[0]); }],
    ['duplicate diagram references', (bundle: any) => { bundle.entities[0].diagramIds.push('group-0001'); }],
    ['invalid hash', (bundle: any) => { bundle.files[0].sha256 = 'wrong'; }],
    ['invalid line', (bundle: any) => { bundle.calls[0].source.line = 0; }],
    ['invalid end line', (bundle: any) => { bundle.calls[0].source.endLine = 1; }],
    ['noninteger line', (bundle: any) => { bundle.calls[0].source.line = 1.5; }],
    ['coverage mismatch', (bundle: any) => { bundle.coverage.classes++; }],
    ['oversized narrow field', (bundle: any) => { bundle.entities[0].id = 'x'.repeat(4097); }],
    ['lone surrogate', (bundle: any) => { bundle.projectName = '\ud800'; }],
    ['prototype keys', (bundle: any) => { Object.defineProperty(bundle, '__proto__', { value: {}, enumerable: true }); }]
  ])('rejects %s', (_name, mutate) => {
    const bundle = fixture(); mutate(bundle);
    expect(() => validateBundle(bundle)).toThrow();
  });
  it('retains long producer names, signatures and call shapes under the aggregate byte limit', () => {
    const bundle = fixture();
    bundle.entities[0].name = 'Type'.repeat(1500);
    bundle.entities[0].symbol = `sample.${bundle.entities[0].name}`;
    bundle.entities[0].members[0].signature = `execute(${'parameter'.repeat(2400)})`;
    bundle.calls[0].expression = 'normalizedCall'.repeat(1500);
    const imported = parseBundle(encode(bundle));
    expect(imported.entities[0].members[0].signature).toBe(bundle.entities[0].members[0].signature);
    expect(imported.calls[0].expression).toBe(bundle.calls[0].expression);
  });
  it.each([
    ['style directive', 'classDiagram\nclass A\nstyle A fill:red'],
    ['init directive', '%%{init: {"securityLevel":"loose"}}%%\nclassDiagram'],
    ['frontmatter', '---\nconfig: {}\n---\nclassDiagram'],
    ['unsupported syntax', 'sequenceDiagram\nAlice->>Bob: hello'],
    ['edge budget', 'classDiagram\nclass A\nclass B\n' + 'A ..> B : creates\n'.repeat(201)],
    ['node budget', 'classDiagram\n' + Array.from({ length: 101 }, (_, index) => `class C${index}`).join('\n')],
    ['render text budget', 'classDiagram\n' + ' '.repeat(128_001)]
  ])('imports %s as inert text but refuses rendering', (_name, code) => {
    const bundle = fixture();
    bundle.diagrams[0].mermaid = code;
    const imported = parseBundle(encode(bundle));
    expect(imported.diagrams[0].mermaid).toBe(code);
    expect(imported.entities[0].name).toBe('Alpha');
    expect(imported.entities[0].members[0].name).toBe('execute');
    expect(() => validateDiagram(imported.diagrams[0].mermaid)).toThrow();
  });
});

describe('bounded Mermaid grammar', () => {
  it('restores decimal label escapes exactly once as printable text, never markup', () => {
    expect(decodeLabelEntities('GET /records/&#123;key&#58;path&#125;')).toBe('GET /records/{key:path}');
    expect(decodeLabelEntities('call#40;input#41;')).toBe('call(input)');
    expect(decodeLabelEntities('&#60;img onerror&#61;alert&#40;1&#41;&#62;')).toBe('<img onerror=alert(1)>');
    expect(decodeLabelEntities('&#38;&#35;60&#59;')).toBe('&#60;');
    expect(decodeLabelEntities('&#0;#9999999;#55296;')).toBe('\ufffd\ufffd\ufffd');
  });
  it('restores escapes split across wrapped SVG text nodes without flattening or decoding twice', () => {
    expect(decodeLabelTextParts(['/records/&', '#12', '3;key', '&#58;path&#125;'])).toEqual(['/records/{', '', 'key', ':path}']);
    expect(decodeLabelTextParts(['', '&#38;', '&#35;60&#59;', ''])).toEqual(['', '&', '#60;', '']);
    expect(decodeLabelTextParts(['plain', '', ' text'])).toEqual(['plain', '', ' text']);
    expect(decodeLabelTextParts([])).toEqual([]);
  });
  it('accepts exporter-shaped class groups, numeric entities, notes and both edge forms', () => {
    expect(() => validateDiagram(fixture().diagrams[0].mermaid)).not.toThrow();
    expect(() => validateDiagram('classDiagram\nclass C001["Box#60;T#62;"] {\n+data : value$\n+get() result\n}\nclass B001["unresolved binding: input"]\nC001 ..> B001 : stores argument / source syntax\nB001 <|-- C001 : declared extends\nnote for C001 "2 more methods / 0 more fields in details"')).not.toThrow();
  });
  it('encodes hostile call labels without producing Mermaid syntax', () => {
    const bundle = fixture();
    bundle.calls[0].expression = '"]\nclick root "https://invalid.example"<svg onload=alert(1)>\u{1f600}';
    const code = callDiagram(bundle.entities.find(entity => entity.id === 'fn')!, bundle.calls);
    expect(code).not.toContain('<svg'); expect(code).not.toContain('https:');
    expect(label('"\\<>\n')).toBe('#34;#92;#60;#62; ');
    expect(() => validateDiagram(code)).not.toThrow();
  });
  it('bounds the call projection without changing input facts', () => {
    const bundle = fixture();
    const calls = Array.from({ length: 200 }, (_, index) => ({ ...bundle.calls[0], id: String(index) }));
    const code = callDiagram(bundle.entities[0], calls);
    expect(code.match(/root -->/g)).toHaveLength(MAX_CALLS);
    expect(calls).toHaveLength(200); expect(() => validateDiagram(code)).not.toThrow();
  });
  it.each([
    '---\ntitle: test\n---\nclassDiagram',
    '%%{init: {"securityLevel":"loose"}}%%\nclassDiagram',
    'classDiagram\nclick A "https://invalid.example"',
    'classDiagram\nclassDef x fill:red',
    'classDiagram\nstyle A fill:red',
    'classDiagram\ncssClass "A" custom',
    'classDiagram\nclass A["<img src=x>"]',
    'classDiagram\nclass A["Box"] {\n}\nlink A "file:///secret"',
    'flowchart LR\nroot["safe"]; click root callback',
    'flowchart LR\nroot["safe"]\nroot --> missing',
    'flowchart LR\nroot["safe"]\nroot["duplicate"]',
    'classDiagram\nclass A {\n+unfinished()',
    'sequenceDiagram\nAlice->>Bob: hello',
    'classDiagram\n' + Array.from({ length: 101 }, (_, index) => `class C${index}`).join('\n'),
    'classDiagram\n' + ' '.repeat(128_000)
  ])('rejects unsafe or unsupported source %#', code => expect(() => validateDiagram(code)).toThrow());
});
