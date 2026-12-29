# `just check` runs every check. CI runs the same command.
# It needs uv, mif-cli, actionlint and shellcheck. A missing tool fails.
set shell := ["bash", "-euo", "pipefail", "-c"]

# The folders whose records must be right
records := "findings examples/supplier-invoice fixtures/tidepool-release/records"

# List the recipes
default:
    @just --list

# Every check
check: lint test records format workflows

# Python lint, and the lock file is up to date
lint:
    uv lock --check
    uv run --locked ruff check scripts tests

# Every test. Fails under 90% coverage
test:
    uv run --locked coverage run -m unittest discover tests
    uv run --locked coverage report

# Each set of records against its ontology, and as a process
records:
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
