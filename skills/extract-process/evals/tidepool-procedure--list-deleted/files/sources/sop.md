---
id: 5b0f6c1a-2d4e-5f60-8a71-93c4d5e6f701
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: How to release Tidepool
summary: The standard operating procedure for releasing the invented tool Tidepool.
namespace: _procedural/processes
tags: [sop, release, invented]
---

# How to release Tidepool

This procedure is invented. It is a fixture for tests, and Tidepool does not exist.

**Purpose:** publish a version that users can install and trust.
**Owner:** the release manager.
**Start when:** the changes for a version are merged.

## 1. Choose the version

The release manager chooses the version number from the list of changes.

- A change that breaks existing use raises the first number.
- A new feature raises the second number.
- A correction raises the third number.

## 2. Run the release check

The build system runs the release check on the exact commit to be released.

If the check fails, a maintainer corrects the fault and the check runs again. Never release a commit that has not passed the check.

## 3. Get approval

A maintainer approves or refuses the release. The person who approves a release must not be the person who pushes its tag.

If the release is refused, stop. The changes wait for a later version.

## 4. Push the tag

The release manager pushes the version tag. A pushed tag cannot be taken back, because users may already have it.

## 5. Publish

The tag starts two jobs at the same time. One publishes the package. The other builds and signs the downloads.

A published package can never be replaced.

## 6. Verify

When both jobs are done, the release manager downloads the files and verifies their signatures.

If a signature does not verify, the release manager withdraws the release and warns users not to install it.

## 7. Finish

The release manager deletes the list of changes when every signature verifies.
