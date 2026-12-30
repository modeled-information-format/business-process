# Lend a tool

This is what our records say about this work. They follow what logs or observation show. Please read it, and tell us what is wrong, what is missing, and what you do in another way. The letters and numbers in brackets say which record a line comes from.

- This shows that it went well:
  - The member could do the work.
  - 1\. No tool \<is\> lost.
- This has to be true before:
  - The member has a card.
- Librarian and Helper answer for it.
- The steps do not have one fixed order.

## The steps

1. It starts with this: A member asks for a tool. (E0)
   - Then comes step 2.
2. Check the card. (A1)
   - It needs this: Card (from The member, old, new or 3).
   - Then comes step 3.
3. May this member borrow it? (D3)
   - It takes judgment.
   - It needs this: List of tools.
   - One of these ways is taken.
   - Yes. Then comes step 4.
   - No. Then the process ends with this: Refused. (E2)
4. What is needed first. (D1)
   - Librarian and Helper decide this.
   - One or more of these ways are taken.
   - Deposit: The tool is expensive. Then comes step 5.
   - Lesson. Then comes step 6.
5. Take a deposit. (A2)
   - Librarian and Helper do this.
   - A decision table gives the answer.
   - It needs this: List of tools.
   - This is how:
     - \- Count it.
     - \+ Write it\_down.
   - It can be undone like this: Give it back.
   - Then comes step 7.
6. Show how it works. (A3)
   - Helper does this.
   - An AI agent does it.
   - Then comes step 7.
7. All is ready. (J1)
   - This waits until every way that was taken is done.
   - Then comes step 8.
8. Hand out the tool. (A4)
   - Helper does this.
   - It has steps of its own, in this process: Hand out. (LEND-2)
   - Something else can happen here: The tool is not there. (X2)
     - Step 6 deals with it.
     - This is how often: Once a month.
     - The owner of the process does not accept this.
   - Then comes step 9.
9. What comes first? (D2)
   - What happens first decides which of these ways is taken.
   - Returned: The member brings it. Then comes step 10.
   - Late: In every other case. Then it goes back to step 8.
10. Look at the tool. (A5)
    - Librarian does this.
    - It is done by hand, without a system.
    - It gives this: List of tools.
    - Something else can happen here: The tool is dirty. (X6)
      - This step deals with it.
    - Then comes step 11.
    - Then the process ends with this: The tool is back. (E1)
11. Repair the tool. (A6)
    - The record of this step is retired.
    - Librarian does this.
    - One call of an AI model does it.
    - Then it is done again.
    - Then comes this, outside this process: Buy a new tool. (OUT)
12. This happens: The week is over. (W1)
    - This is when: Seven days after the tool was handed out.

## What else can happen

- This can happen: The power is out. (X1)
- This can happen: The tool is broken. (X3)
  - This deals with it: Buy a new tool. (OUT)
  - The owner of the process accepts this.

## The rules

- The library shall lend one tool at a time. The library shall keep a list. (R1)
  - It is only proposed so far.
  - It is about the whole process.
  - It is about this: Refused. (E2)
  - It is about this: The power is out. (X1)
  - It is a preference.
  - This is the way to an exception: Ask the librarian.

## What we need to know

- Who does this: Check the card? (A1)
- How is this done: Check the card? (A1)
- What does this mean: A \*valid\* card? (A1)
- Who decides this: May this member borrow it? (D3)
- When is "Lesson" the answer to this: What is needed first? (D1)
- Do all of these come, or only one: "Repair the tool" and "The tool is back"? They follow this: Look at the tool. (A5)
- Do all of these come, or only one: "Repair the tool" and "Buy a new tool"? They follow this: Repair the tool. (A6)
- What do you do when this happens: The power is out? (X1)
- Is one tool the limit? (S1) Our sources do not agree:
  - One tool. (EV-1)

## Who said that it is right

- Lend a tool. (LEND) Librarian on 2026-12-28.
- Look at the tool. (A5) Librarian on 2026-12-28, Helper on 2026-12-29.
