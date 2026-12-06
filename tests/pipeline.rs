//! Shared offline pipeline fixtures. This file is also a harmless empty test target.
#![cfg(unix)]
#![allow(dead_code)]

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;
use std::time::SystemTime;
use tempfile::{tempdir, TempDir};

pub fn cli() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ideomancer"));
    for key in [
        "IDEOMANCER_AGENT",
        "IDEOMANCER_MODEL",
        "IDEOMANCER_PYTHON",
        "IDEOMANCER_MMDC",
        "IDEOMANCER_NODE",
        "IDEOMANCER_TYPESCRIPT",
    ] {
        command.env_remove(key);
    }
    command
}

pub fn success(output: &Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).expect("exactly one JSON document")
}

pub fn failure(output: &Output) {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
}

pub fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

pub fn write_json(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}

pub fn hash(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}

pub fn python() -> &'static Path {
    static PYTHON: OnceLock<PathBuf> = OnceLock::new();
    PYTHON.get_or_init(|| {
        let output = Command::new(
            std::env::var_os("IDEOMANCER_TEST_PYTHON").unwrap_or_else(|| "python3".into()),
        )
        .args(["-I", "-S", "-c", "import sys; print(sys.executable)"])
        .output()
        .expect("trusted Python is required only for the synthetic mock executable");
        assert!(output.status.success(), "{output:?}");
        let path = PathBuf::from(String::from_utf8(output.stdout).unwrap().trim());
        assert!(path.is_absolute());
        path
    })
}

pub fn executable(directory: &Path, name: &str, body: &str) -> PathBuf {
    let script = directory.join(format!("{name}.py"));
    fs::write(&script, body).unwrap();
    let path = directory.join(name);
    let quote = |p: &Path| format!("'{}'", p.to_str().unwrap().replace('\'', "'\\''"));
    fs::write(
        &path,
        format!(
            "#!/bin/sh\nexec {} -I -S {} \"$@\"\n",
            quote(python()),
            quote(&script)
        ),
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

pub fn artifacts(root: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut result = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(parent) = pending.pop() {
        for entry in fs::read_dir(parent).unwrap() {
            let path = entry.unwrap().path();
            if fs::symlink_metadata(&path).unwrap().is_dir() {
                pending.push(path);
            } else {
                result.insert(
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    (
                        fs::read(&path).unwrap(),
                        fs::metadata(&path).unwrap().modified().unwrap(),
                    ),
                );
            }
        }
    }
    result
}

pub struct Fixture {
    pub temp: TempDir,
    pub directory: PathBuf,
    pub root: PathBuf,
    pub out: PathBuf,
    pub agent: PathBuf,
    pub log: PathBuf,
    pub marker: PathBuf,
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}

impl Fixture {
    pub fn new() -> Self {
        let temp = tempdir().unwrap();
        let directory = fs::canonicalize(temp.path()).unwrap();
        let root = directory.join("synthetic source");
        fs::create_dir(&root).unwrap();
        let marker = directory.join("TARGET_MUST_NOT_EXECUTE");
        fs::write(root.join("app.py"), format!(
            "from pathlib import Path\nPath({}).touch()\nPRIVATE_SOURCE_LITERAL = 'private-source-needle'\nfrom fastapi import APIRouter\nrouter = APIRouter()\n@router.get('/items')\ndef endpoint():\n    return helper()\ndef helper():\n    return 42\nclass Service:\n    def run(self):\n        return helper()\n",
            serde_json::to_string(&marker).unwrap(),
        )).unwrap();
        let agent = executable(&directory, "mock agent ; literal", AGENT);
        Self {
            out: directory.join("exact interpretation run"),
            log: directory.join("agent.jsonl"),
            temp,
            directory,
            root,
            agent,
            marker,
        }
    }

    pub fn command(&self) -> Command {
        let mut command = cli();
        command
            .current_dir(&self.directory)
            .env("PIPELINE_LOG", &self.log)
            .env("PIPELINE_ROOT", &self.root)
            .env("PIPELINE_MODE", "valid");
        command
    }

    pub fn extract_command(&self) -> Command {
        let mut command = self.command();
        command
            .arg("extract")
            .arg(&self.root)
            .arg("--out")
            .arg(self.directory.join("extractions"))
            .args(["--python-backend", "native", "--json", "--python"])
            .arg(self.directory.join("missing python"));
        command
    }

    pub fn extract(&self) -> Value {
        success(&self.extract_command().output().unwrap())
    }

    pub fn saved(report: &Value) -> PathBuf {
        let path = PathBuf::from(report["catalogDirectory"].as_str().unwrap());
        assert!(path.is_absolute());
        path
    }

    pub fn interpret(&self, input: &Path) -> Command {
        let mut command = self.command();
        command
            .arg("interpret")
            .arg(input)
            .arg("--out")
            .arg(&self.out)
            .arg("--agent")
            .arg(&self.agent)
            .args(["--model", "offline-model"]);
        command
    }

    pub fn export(&self, input: &Path) -> Command {
        let mut command = self.command();
        command.arg("explore").arg(input).arg("--export");
        command
    }

    pub fn calls(&self) -> Vec<Value> {
        match fs::read_to_string(&self.log) {
            Ok(log) => log
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => panic!("{error}"),
        }
    }

    pub fn plan(&self) -> Value {
        read_json(&self.out.join("plan.json"))
    }

    pub fn batch_dirs(&self) -> Vec<PathBuf> {
        self.plan()["batches"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["blockedReason"].is_null())
            .map(|row| {
                self.out
                    .join("batches")
                    .join(row["batchId"].as_str().unwrap())
            })
            .collect()
    }

    pub fn first_batch(&self) -> PathBuf {
        self.batch_dirs().into_iter().next().unwrap()
    }

    pub fn packet(&self) -> Value {
        read_json(&self.first_batch().join("packet.json"))
    }

    pub fn request(&self) -> Value {
        read_json(&self.first_batch().join("attempt-0001.request.json"))
    }

    pub fn batch_state(&self) -> Value {
        read_json(&self.first_batch().join("state.json"))
    }

    pub fn aggregate(&self) -> Value {
        read_json(&self.out.join("manifest.json"))
    }

    pub fn manifests(&self) -> Vec<Value> {
        self.aggregate()["batches"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| !row["manifest"].is_null())
            .map(|row| row["manifest"].clone())
            .collect()
    }

    pub fn safe(&self) {
        assert!(!self.marker.exists(), "target application executed");
    }
}

const AGENT: &str = r#"import json, os, sys, time
from pathlib import Path
assert len(sys.argv) == 5 and sys.argv[1:3] == ['execute', '--request'] and sys.argv[4] == '--json'
path = Path(sys.argv[3])
assert path.is_absolute()
request = json.loads(path.read_text())
assert request['protocolVersion'] == 'agent-execution.v1'
assert request['requestId'] and request['instructions'] and request['responseSchema']
assert 100 <= request['timeoutMs'] <= 600000
assert os.path.commonpath([os.getcwd(), os.environ['PIPELINE_ROOT']]) != os.environ['PIPELINE_ROOT']
packet = request['input']
assert packet == json.loads((path.parent / 'packet.json').read_text())
assert packet['schemaVersion'] in ('ideomancer.interpretation-packet.v1', 'ideomancer.interpretation-packet.v2')
assert isinstance(packet['coverage']['complete'], bool)
assert len(packet['baselineSha256']) == 64
assert packet['deliveredEntityIds'] == [e['entityId'] for e in packet['entities']]
assert packet['deliveredGroupIds'] == [g['id'] for g in packet['groups']]
assert all(set(e) == {'factId', 'source'} for e in packet['evidence'])
if packet['schemaVersion'] == 'ideomancer.interpretation-packet.v2':
    assert isinstance(packet['coverage']['sourceComplete'], bool)
    for target in packet['entities'] + packet['groups']:
        context = target['context']
        delivered = len(target['members'] if 'entityId' in target else target['entityIds'])
        assert context['deliveredMemberCount'] == delivered
        assert context['totalMemberCount'] == delivered + context['omittedMemberCount']
        assert context['membersComplete'] == (context['omittedMemberCount'] == 0)
        assert isinstance(context['omittedFields'], list) and context['omissionReason']
batch_id = path.parent.name
log_path = Path(os.environ['PIPELINE_LOG'])
previous = [json.loads(line) for line in log_path.read_text().splitlines()] if log_path.exists() else []
batch_call = 1 + sum(call.get('batchId') == batch_id for call in previous)
with log_path.open('a') as log:
    log.write(json.dumps({'request': request, 'batchId':batch_id, 'batchCall':batch_call,
        'call':len(previous)+1, 'cwd': os.getcwd(), 'args': sys.argv[1:]}) + '\n')
mode = os.environ.get('PIPELINE_MODE', 'valid')
if os.environ.get('PIPELINE_FAIL_BATCH') == batch_id and batch_call == 1: sys.exit(7)
if mode == 'nonzero': sys.exit(7)
if mode in ('timeout', 'noisy_timeout'):
    if mode == 'noisy_timeout':
        for _ in range(256):
            sys.stdout.write('x' * 8192)
            sys.stderr.write('x' * 8192)
        sys.stdout.flush(); sys.stderr.flush()
    time.sleep(30)
if mode in ('indeterminate', 'failure'):
    print(json.dumps({'protocolVersion':'agent-execution.v1', 'requestId':request['requestId'],
        'status':'failed', 'error':'private-provider-needle\u001b' + 'x'*8192,
        'errorKind':'indeterminate' if mode == 'indeterminate' else 'configuration'}))
    sys.exit(1)
entity = packet['entities'][0] if packet['entities'] else None
proof = entity['evidenceIds'][:1] if entity else []
manifest = {'schemaVersion':'ideomancer.interpretation.v1', 'baselineSha256':packet['baselineSha256'],
    'entityOverrides':[], 'groupOverrides':[], 'uncertainties':[]}
if entity:
    manifest['entityOverrides'] = [{'entityId':entity['entityId'], 'label':os.environ.get('PIPELINE_LABEL', 'Grounded label'),
        'secondaryLabel':'Saved declaration', 'description':'Static naming, not runtime proof.',
        'evidenceIds':proof, 'rationale':'Delivered declaration citation.'}]
if packet['groups']:
    group = packet['groups'][0]
    manifest['groupOverrides'] = [{'groupId':group['id'], 'label':'Grounded group', 'description':'Saved membership.',
        'evidenceIds':group['evidenceIds'][:1] or [packet['evidence'][0]['factId']], 'rationale':'Delivered grouping citation.'}]
item = manifest['entityOverrides'][0] if entity else None
if mode == 'all_targets':
    manifest['entityOverrides'] = [dict(item, entityId=e['entityId'], evidenceIds=e['evidenceIds'][:1]) for e in packet['entities']]
    manifest['groupOverrides'] = [dict(manifest['groupOverrides'][0], groupId=g['id'],
        evidenceIds=g['evidenceIds'][:1] or [packet['evidence'][0]['factId']]) for g in packet['groups']]
if mode == 'group_only': manifest['entityOverrides'] = []
if mode == 'empty': manifest['entityOverrides'] = []; manifest['groupOverrides'] = []
elif mode == 'bad_hash': manifest['baselineSha256'] = '0'*64
elif mode == 'bad_schema': manifest['schemaVersion'] = 'ideomancer.architecture.v1'
elif mode == 'old_proposal': manifest = {'schemaVersion':'ideomancer.architecture.v1','snapshotId':'old','name':'Old','components':[],'relationships':[],'uncertainties':[]}
elif mode == 'unknown_entity': item['entityId'] = 'undelivered-entity'
elif mode == 'unknown_group': manifest['groupOverrides'] = [{'groupId':'undelivered-group','label':'Foreign','description':'','evidenceIds':proof,'rationale':'Foreign'}]
elif mode == 'unknown_citation': item['evidenceIds'] = ['undelivered-fact']
elif mode == 'inventory_citation': item['evidenceIds'] = [os.environ['PIPELINE_FOREIGN_CITATION']]
elif mode == 'duplicate_entity': manifest['entityOverrides'].append(dict(item))
elif mode == 'duplicate_group':
    assert manifest['groupOverrides']
    manifest['groupOverrides'].append(dict(manifest['groupOverrides'][0]))
elif mode == 'empty_citations': item['evidenceIds'] = []
elif mode == 'duplicate_citation': item['evidenceIds'] = proof * 2
elif mode == 'blank_rationale': item['rationale'] = '  '
elif mode == 'blank_label': item['label'] = '  '
elif mode == 'long_label': item['label'] = 'x'*4097
elif mode == 'unsafe_label': item['label'] = 'unsafe\u0000'
elif mode == 'unknown_field': item['ownerId'] = 'invented'
elif mode == 'unknown_manifest_field': manifest['components'] = []
elif mode == 'missing_field': del item['secondaryLabel']
elif mode == 'wrong_type': manifest['entityOverrides'] = 'invalid'
elif mode == 'change_input': Path(os.environ['PIPELINE_MUTATE']).write_text('{}')
elif mode == 'change_output': (path.parent / 'notes.txt').write_text('operator notes')
response = {'protocolVersion':'agent-execution.v1','requestId':request['requestId'],
    'model':'reported-mock-model','status':'completed','output':manifest}
if mode == 'bad_request': response['requestId'] = 'foreign'
elif mode == 'bad_protocol': response['protocolVersion'] = 'future'
elif mode == 'bad_status': response['status'] = 'failed'
elif mode == 'unknown_envelope': response['extra'] = True
elif mode == 'missing_output': del response['output']
elif mode == 'fenced': print('```json\n' + json.dumps(response) + '\n```'); sys.exit(0)
elif mode == 'invalid_json': print('{private-provider-needle'); sys.exit(0)
text = json.dumps(response)
if mode == 'duplicate_key': text = text.replace('"schemaVersion":', '"schemaVersion":"duplicate", "schemaVersion":', 1)
print(text)
"#;
