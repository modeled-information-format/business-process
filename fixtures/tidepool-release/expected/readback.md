# Release Tidepool

This is what our records say about this work. They follow what documents say. Please read it, and tell us what is wrong, what is missing, and what you do in another way. The letters and numbers in brackets say which record a line comes from.

- This is what it is for: Publish a version that users can install and trust.
- This starts it: The changes for a version are merged.
- This comes out of it: The version is announced, refused or withdrawn.
- It can end in these ways: Released, Refused, Withdrawn.
- Release manager answers for it.

## The steps

1. It starts with this: Changes are merged. (REL-E1)
   - Then comes step 2.
2. Choose the version. (REL-A1)
   - Release manager does this.
   - It is done by hand, without a system.
   - Then comes step 3.
3. Run the release check. (REL-A2)
   - Build system does this.
   - A program does it, without a person.
   - It gives this: Check result (pass or fail).
   - That is done when this is true: The result is recorded on the commit.
   - It can be undone.
   - Then comes step 4.
4. Did the release check pass? (REL-D1)
   - One of these ways is taken.
   - Pass: The check passed. Then comes step 6.
   - Fail: The check failed. Then comes step 5.
5. Correct the fault. (REL-A3)
   - Maintainer does this.
   - It is done by a person in a system.
   - It can be undone.
   - Then it goes back to step 3.
6. Approve or refuse the release. (REL-A4)
   - Maintainer does this.
   - It is done by a person in a system.
   - It can be undone.
   - Then comes step 7.
7. Did a maintainer approve the release? (REL-D2)
   - Maintainer decides this.
   - It takes judgment.
   - One of these ways is taken.
   - Approved: A maintainer approved the release. Then comes step 8.
   - Refused: A maintainer refused the release. Then the process ends with this: Refused. (REL-E3)
8. Push the tag. (REL-A5)
   - Release manager does this.
   - It is done by a person in a system.
   - It cannot be undone.
   - Then comes step 9.
9. Start both publishing jobs. (REL-D3)
   - All of these ways are taken at the same time.
   - Package: Always. Then comes step 10.
   - Downloads: Always. Then comes step 11.
10. Publish the package. (REL-A6)
    - Build system does this.
    - A program does it, without a person.
    - It cannot be undone.
    - Something else can happen here: The package index is slow. (REL-X1)
      - You see it by this: The publish job does not finish.
      - This is done then: The release manager waits ten minutes and restarts the job.
      - This is why: The package index is slow.
    - Then comes step 12.
11. Build and sign the downloads. (REL-A7)
    - Build system does this.
    - A program does it, without a person.
    - It can be undone.
    - Then comes step 12.
12. Both jobs are done. (REL-D4)
    - This waits until every way that leads here is done.
    - Then comes step 13.
13. Verify the signatures. (REL-A8)
    - Release manager does this.
    - It is done by a person in a system.
    - It gives this: Signature result (pass or fail).
    - That is done when this is true: The signature of every file was checked.
    - It can be undone.
    - Then comes step 14.
14. Does every signature verify? (REL-D5)
    - Release manager decides this.
    - One of these ways is taken.
    - Verified: Every signature verifies. Then comes step 15.
    - Not verified: A signature does not verify. Then comes step 16.
15. Announce the version. (REL-A9)
    - Release manager does this.
    - It is done by a person in a system.
    - Then the process ends with this: Released. (REL-E2)
16. Withdraw the release. (REL-A10)
    - Release manager does this.
    - It is done by a person in a system.
    - Then the process ends with this: Withdrawn. (REL-E4)

## The rules

- The release process shall have a release approved by a person other than the one who pushes its tag. (RULE-1)
  - It is about steps 6 and 8.
  - It comes from this: Release procedure, section 3.
  - It has no exception.
- The release process shall release only a commit that has passed the release check. (RULE-2)
  - It is about steps 3 and 8.
  - It comes from this: Release procedure, section 2.
  - It has no exception.

## What we need to know

- Is every release approved? (DIS-1) Our sources do not agree:
  - A maintainer approves or refuses every release. (EV-17)
  - Every release is approved first. (EV-15)
  - The release manager pushes the tag when nobody is around. (EV-12)
  - 2 of 9 tagged releases have no approval. (RUN-1)
- Does the owner of the process accept this: The package index is slow? (REL-X1)
- Is every release verified before it is announced? (DIS-2) Our sources do not agree:
  - A version is announced when every signature verifies. (EV-11)
  - The release manager once announced a version without checking it. (EV-14)
  - 1 of 8 announced releases has no verification. (RUN-1)

## Who said that it is right

Nobody has said so yet.
