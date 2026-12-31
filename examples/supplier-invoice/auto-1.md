---
id: b0d2b09a-4160-5717-9050-76c52334992f
type: procedural
created: '2026-12-29T09:00:00Z'
modified: '2026-12-29T09:00:00Z'
title: Match invoices automatically
summary: Code compares the invoice with the purchase order. People keep the cases it cannot match.
namespace: _procedural/automations
ontology:
  '@type': OntologyReference
  id: business-process
  version: 0.4.0
entity:
  name: Match invoices automatically
  entity_type: automation-specification
  entity_id: AUTO-1
  execution_type: code
  status: draft
  source_definition_id: PAY
  source_definition_version: '1'
  permitted_actions:
  - Read invoices
  - Read purchase orders
  - Write a match result
  forbidden_actions:
  - Approve or send a payment
  limits:
  - Stop after 20 failed matches in one hour
  - Hand every invoice without an order number to the clerk
  approval:
    needed: sampled-after
    approver_role: Accounts clerk
    approver_sees:
    - Invoice
    - Purchase order
    - Match result
  tool_rules:
  - action: Read invoices
    tool: Mailbox
    operation: Read invoice
    rule: permit
    effect: read
  - action: Read purchase orders
    tool: Finance system
    operation: Read purchase order
    rule: permit
    effect: read
  - action: Write a match result
    tool: Finance system
    operation: Write match result
    rule: permit
    effect: commit
  - action: Approve or send a payment
    tool: Finance system
    operation: Approve payment
    rule: forbid
  - action: Approve or send a payment
    tool: Finance system
    operation: Send payment
    rule: forbid
  workflow_steps:
  - tool: Mailbox
    operation: Read invoice
    inputs:
    - Invoice number
    gives:
    - Order number
    - Invoice amount
  - tool: Finance system
    operation: Read purchase order
    inputs:
    - Order number
    gives:
    - Order amount
  - tool: Finance system
    operation: Write match result
    inputs:
    - Invoice number
    - Match result
  stop_rules:
  - label: 20 failed matches in one hour
    count_of: failed
    at_least: 20
    within_minutes: 60
    then: stop
  duplicate_key:
  - Invoice number
  stop_method: The finance manager turns off the scheduled job
  fallback: The clerk matches by hand
  duplicate_protection: One result for each invoice number
  test_cases:
  - case: Amounts agree
    expected_result: agrees
    expected_path:
    - PAY-A1
    - PAY-D1
    - PAY-A2
  - case: Order number missing
    expected_result: handed to the clerk, who does PAY-A1 by hand
relationships:
- type: automates
  target: urn:mif:6b69b176-60ad-543c-998d-959389751014
- type: based-on-assessment
  target: urn:mif:154295b0-23f6-56ef-af2f-ba603559302e
- type: process-owned-by
  target: urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693
- type: measured-by
  target: urn:mif:311c1f35-5fd4-57aa-bb6f-71cb2befa0b8
temporal:
  validFrom: '2026-12-29T09:00:00Z'
  recordedAt: '2026-12-29T09:00:00Z'
provenance:
  sourceType: agent_inferred
  sourceRef: invented-example
  agent: claude-opus-5-6
---

# Match invoices automatically

Code compares the invoice with the purchase order. People keep the cases it cannot match.

This record is invented. It shows how the draft ontology is used.

## Relationships

- automates [Match invoice to purchase order](urn:mif:6b69b176-60ad-543c-998d-959389751014)
- based-on-assessment [Should matching be automated?](urn:mif:154295b0-23f6-56ef-af2f-ba603559302e)
- process-owned-by [Finance manager](urn:mif:f31c71ce-9efd-5b98-bdf8-e6bfa41bd693)
- measured-by [Invoices matched correctly](urn:mif:311c1f35-5fd4-57aa-bb6f-71cb2befa0b8)
