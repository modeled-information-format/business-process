# Runbook: publish a schema version

This runbook is invented. It is a text for tests.

Kelpie is a registry of data schemas. Readers fetch a schema by its address, so they rely on it to stay as it is. The registry team owns this runbook.

## Before you start

You need write access to the registry. The runbook starts when somebody adds the label `publish` to a pull request.

## Steps

1. The author raises the version number in `schema.json`.
2. The build server validates the schema:

   ```bash
   kelpie validate schema.json --strict
   ```

   If it reports an error, the author corrects the schema and the build server validates it again.
3. The author writes the change note.
4. The reviewer compares the change note with the schema, and then accepts or rejects the release. A rejected release goes no further: the author closes the pull request.
5. After acceptance, the release bot merges the pull request, creates the tag and uploads the schema to the registry.

   ```bash
   kelpie upload schema.json --tag v1.4.0
   ```

6. Wait ten minutes. The registry needs this time to copy the file to its mirrors.
7. The release bot downloads the schema from a mirror and compares its digest with that of the uploaded file.
   - Same digest: the release bot marks the version as public. The release is complete.
   - Different digest: the release bot removes the version from the index, and the registry team investigates.

## Rules

- A public version is never changed.
- The reviewer must not be the author.
- Every upload needs a signed commit.

## Good to know

In the first year, somebody copied each file to the mirrors by hand. That is no longer done.

Sometimes the upload fails because the registry is overloaded. The release engineer then repeats it by hand, usually early the next morning.
