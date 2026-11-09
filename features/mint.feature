Feature: mint — an address for everything that has none, exactly once

  `req mint [<glob>]` assigns an id to every requirement and criterion that carries
  none, prints what it minted, and never touches an id that is already there. It
  edits the operator's own files, so a run lands every edit or none of them.

  Ledger: R1 R2 R3 R10 R16 R18 R19 R20 R21 R34 R38 R40 R41 R42

  @R1 @R10 @R38 @req.acc.mint.assigns_only_to_unminted
  Scenario: One unminted requirement gains an id while the minted one stays byte-identical
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.

      ## The system shall reject an order with no line item
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And "a.req.md" contains "## `req-x-8cda` — The system shall accept a submitted order"
    And every requirement in "a.req.md" carries an id

  @R1 @R18 @R38 @req.acc.mint.assigns_only_to_unminted
  Scenario: Many unminted requirements across many documents are all addressed
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a submitted order

      ## The system shall reject an order with no line item
      """
    And a document "b.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall retain an accepted order for seven years
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And every requirement in "a.req.md" carries an id
    And every requirement in "b.req.md" carries an id
    And "a.req.md" carries 2 distinct ids
    And "b.req.md" carries 1 distinct ids

  @R1 @R2 @R19 @req.acc.mint.refuses_to_overwrite
  Scenario: A document with nothing to mint is left byte-unchanged
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And "a.req.md" is byte-unchanged

  @R2 @R19 @req.acc.mint.refuses_to_overwrite
  Scenario: A second mint run changes nothing the first run wrote
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a submitted order

      ### Acceptance

      - The response carries the assigned order id.
      """
    And the id registry records every id in the documents
    When I run req "mint"
    And I remember "a.req.md"
    And I run req "mint"
    Then the exit code is 0
    And "a.req.md" is byte-identical to what I remembered

  @R3 @req.acc.mint.assigns_only_to_unminted
  Scenario: mint prints what it minted, on stdout
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a submitted order
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And stdout contains "a.req.md"
    And stderr is empty

  @R3 @req.acc.mint.assigns_only_to_unminted
  Scenario: A run that mints nothing lists no id
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And stdout does not contain "req-x-8cda"
    And stderr is empty

  @R16 @R21 @R41 @req.acc.mint.child_numbers_are_not_reused
  Scenario: The first criterion of a requirement takes child number one
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - The response carries the assigned order id.
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And "a.req.md" contains "`req-x-8cda.1`"
    And every acceptance criterion in "a.req.md" carries an id

  @R16 @R21 @R41 @req.acc.mint.child_numbers_are_not_reused
  Scenario: A second criterion takes the number after the one already there
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - An order with no line item is rejected.
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And "a.req.md" contains "`req-x-8cda.2`"
    And every acceptance criterion in "a.req.md" carries an id

  @R21 @R41 @req.acc.mint.child_numbers_are_not_reused
  Scenario: A retired child number is never reused
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - `req-x-8cda.3` An order with no line item is rejected.
      - The order is retrievable by its id.
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And "a.req.md" contains "`req-x-8cda.4`"
    And "a.req.md" does not contain "`req-x-8cda.2`"
    And every acceptance criterion in "a.req.md" carries an id

  @R20 @R40 @req.acc.mint.registry_is_the_full_set
  Scenario: A narrowed glob never issues an id that is live in an unmatched document
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a submitted order
      """
    And a document "b.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall retain an accepted order
      """
    And the id registry records every id in the documents
    When I run req "mint a.req.md"
    Then the exit code is 0
    And "b.req.md" is byte-unchanged
    And "a.req.md" does not contain "req-x-8cda"
    And every requirement in "a.req.md" carries an id

  @R34 @R42 @req.acc.mint.is_all_or_nothing
  Scenario: A set whose second document refuses leaves the first byte-unchanged
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a submitted order
      """
    And a document "b.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order

      ### Acceptance

      1. `req-x-q11c.1` A retrieval at day 2555 returns the order unchanged.
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 2
    And "a.req.md" is byte-unchanged
    And "b.req.md" is byte-unchanged
    And stderr contains "b.req.md"

  @R34 @R42 @req.acc.mint.is_all_or_nothing
  Scenario: A set with nothing wrong in it writes every document
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a submitted order
      """
    And a document "b.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall retain an accepted order
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And every requirement in "a.req.md" carries an id
    And every requirement in "b.req.md" carries an id
