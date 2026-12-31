# `just check` runs every check. CI runs the same command.
# It needs uv, Node.js 20.12 or newer, Rust with cargo-llvm-cov and cargo-deny, mif-cli, actionlint and shellcheck. A missing tool fails.
# The first run fetches the official schemas of BPMN and DMN from omg.org.
set shell := ["bash", "-euo", "pipefail", "-c"]

# The folders whose records must be right
records := "findings examples/supplier-invoice fixtures/tidepool-release/records processes/mif-release/mif-rs processes/mif-release/organization"

# List the recipes
default:
    @just --list

# Every check
check: lint other-tools test rust records format workflows

# Python lint, and the lock file is up to date
lint:
    uv lock --check
    uv run --locked ruff check scripts skills tests demo

# Independent readers of BPMN and DMN, which the tests ask. The versions are fixed
other-tools:
    npm ci --prefix tests/other-tools --ignore-scripts --no-audit --no-fund

# Every test. Fails under 90% coverage
test:
    uv run --locked coverage run -m unittest discover tests
    uv run --locked coverage report

# The Rust crates: format, lint, tests with 90% coverage, documentation, dependencies, oldest Rust version
rust:
    cargo fmt --all -- --check
    cargo clippy --locked --workspace --all-targets -- -D warnings
    cargo llvm-cov --locked --workspace --fail-under-lines 90
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
    cargo deny --locked check
    cargo +1.95 check --locked --workspace

# Each set of records against its ontology, and as a process
records:
    for folder in {{records}}; do cargo run --quiet --locked -- check "$folder"; done
    for folder in {{records}}; do uv run --locked python scripts/check_process_records.py "$folder"; done

# Each record against the MIF schema, level 3. A folder without records fails
format:
    for folder in {{records}}; do \
        found=0; \
        while IFS= read -r -d '' file; do \
            mif-cli validate "$file" --level 3 >/dev/null; found=$((found + 1)); \
        done < <(find "$folder" -name '*.md' -print0); \
        test "$found" -gt 0; echo "$folder: $found records are valid MIF"; \
    done

# Workflows. actionlint reads their scripts with shellcheck, but says nothing when it is missing
workflows:
    shellcheck --version >/dev/null
    actionlint

# The documentation site, with the demonstration as a capture, built and with its links checked. Not in check
site: other-tools
    cargo build --quiet --locked
    rm -rf site/public/demonstration
    uv run --locked python demo/capture.py site/public/demonstration
    uv run --locked python demo/record_pages.py site/src/content/docs/records
    npm ci --prefix site --no-audit --no-fund
    npm run build --prefix site
    npm run check-links --prefix site

# The demonstration as a static page that runs nothing: every result is asked from the command once. Not in check
demo-static folder: other-tools
    cargo build --quiet --locked
    uv run --locked python demo/capture.py {{folder}}

# A page in the browser that runs the command on the invented example and on the real release process. Not in check
demo port="8765": other-tools
    cargo build --quiet --locked
    uv run --locked python demo/server.py {{port}}

# It prints the time and memory of each run. It needs mif-retrieval 0.22.0
# Exact answers from about 4,100 invented records, and as many records and links in the graph and the index. Not in check
scale folder=`mktemp -d`:
    uv run --locked python scripts/scale_records.py make "{{folder}}/made"
    uv run --locked python scripts/scale_records.py check "{{folder}}/made" --index

# It fails too if the questions are not those that these records give
# 300 search questions about the same records, held to the gates of mif-retrieval and to the recorded
# baseline, with the ordinary words of the ontology. It needs mif-retrieval 0.22.0. Not in check
search folder=`mktemp -d`:
    uv run --locked python scripts/scale_records.py make "{{folder}}/made"
    cp -R evals/process-search "{{folder}}/eval"
    mif-retrieval eval generate --corpus "{{folder}}/made/records" --name process-scale --eval-dir "{{folder}}/eval"
    cmp "{{folder}}/eval/gold/process-scale.jsonl" evals/process-search/gold/process-scale.jsonl
    mif-retrieval eval run --corpus "{{folder}}/made/records" --name process-scale --eval-dir "{{folder}}/eval" \
        --ontologies .mif/ontologies --time 20 --gates full --report "{{folder}}/search.json"
