# æ jaula · a cage for agent code

Agent-written JavaScript runs inside [openai/jillclimb](https://github.com/openai/jillclimb) (pinned `0ebfe1c`): no network, no system, a fuel ceiling, and a snapshot sealed as a receipt. The host decides; the guest proposes. HUMAN://ROOT.

Español: [README.es.md](README.es.md)

## What the test shows (measured 2026-12-22, aarch64)
| case | result |
| --- | --- |
| agent builds an `ae.walk/0.1` plan | 103 chars, `fetch`, `XMLHttpRequest`, `process`, `require` all undefined, 1,972 fuel of 1,000,000 |
| `while (true) {}` with 50,000 fuel | pauses (future pending on 3 polls); the host is never blocked and chooses whether to grant more |
| snapshot of the realm | 142,959 bytes, sha256 in [receipt.json](receipt.json) |

## Run it
1. Clone jillclimb at `0ebfe1cd020ea3e119eb54b6032e7ad606cece77` and install its pinned tools (`mise install --locked`).
2. Copy `tests/suites/jaula/` from this repo into the same path in jillclimb.
3. `bazel test //tests/suites/jaula:jaula`

On a small machine add `--jobs=1 --run_validations=false --host_jvm_args=-Xmx768m`. The first build compiles ~12,900 actions.

## Honest limits
- jillclimb is experimental and shared "as is" by its authors.
- The snapshot hash is a fingerprint of this run, not a signature.
- Not wired into Hermes yet.

## Credits
jillclimb © OpenAI, Apache-2.0. This test: Apache-2.0. L:// Instituto Luterano Latinoamericano · Yæl Méndez · #opensourceware
