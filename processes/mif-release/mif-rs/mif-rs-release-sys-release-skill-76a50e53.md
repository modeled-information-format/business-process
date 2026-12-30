---
id: "100b6046-3274-540a-a1a8-c910174342df"
type: "semantic"
created: "2026-12-30T00:00:00Z"
modified: "2026-12-30T00:00:00Z"
title: "/release skill"
summary: "/release skill. A draft taken from the sources."
namespace: "_semantic/entities"
ontology:
  '@type': "OntologyReference"
  id: "business-process"
  version: "0.3.0"
entity:
  name: "/release skill"
  entity_type: "component"
  entity_id: "MIF-RS-RELEASE-SYS-release-skill-76a50e53"
  responsibility: "Print the help text; Resolve the package list, the binary list and the owner/repo; Check the current publish state; Confirm with the user whether that is intentional; Check out main and pull it; Bump the version component; Ask about the argument; State the resolved version in the first progress message; Check that the new version is greater; Check that the tag does not already exist; Check that `CHANGELOG.md` has content under Unreleased; Ask the user what this release contains; Check that the latest pipeline run on main is green; Raise the version mismatch; Branch off main; Update the workspace version in `Cargo.toml`; Regenerate `Cargo.lock`; Insert the new version heading in `CHANGELOG.md`; Update the compare links in `CHANGELOG.md`; Update the example versions in `SECURITY.md`; Update the version and the release date in `CITATION.cff`; Validate locally; Commit the release prep; Push the release branch; Open the PR; Monitor the PR; Fix the failure; Report the failure; Merge the PR; Check out main and pull the merge; Confirm that HEAD is the release commit; Create the annotated tag on the merge commit; Push the tag; Check whether the Homebrew workflow is enabled; Check whether the tap repo exists; Record that Homebrew is skipped; Dispatch the Homebrew workflow manually; Investigate the trigger; Watch the runs; Report each run as it lands; Report the step conclusions of the publish run and the skipped crates; Resolve the binary list for the verification; Download the release assets; Verify the provenance of each binary; Verify the SBOM binding of each binary; Verify the checksums; Download each published crate; Verify the attestation of each crate; Check the version of each crate on crates.io; Verify the attestation of each container image; Summarize the release for the user; Say what is pending and what unblocks it"
temporal:
  validFrom: "2026-12-30T00:00:00Z"
  recordedAt: "2026-12-30T00:00:00Z"
provenance:
  sourceType: "agent_inferred"
  agent: "Claude Code with Claude Opus 5.6: five separate readers, one model; differences settled with the source"
  sourceRef: "modeled-information-format/mif-rs/blob/5fa392c29bdf4dde348ab3aab84fef58629d885c/docs/runbooks/RELEASING.md, modeled-information-format/mif-rs/blob/3c7a94a2394b04f173f407b76fc4161e009f582e/.github/skills/release/SKILL.md"
---

# /release skill

/release skill. A draft taken from the sources.
