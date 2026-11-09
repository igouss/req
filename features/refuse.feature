Feature: refusal — exit 2 when no conforming projection can be written

  Exit 2 is reserved for "no conforming projection can be written". Every refusal
  names the offending construct and where it is, and writes nothing at all: a crash
  must never read as clean.

  Ledger: R9 R11 R12 R13 R15 R17 R22 R23 R30 R31 R50 R51 R52 R53 R54

  @R9 @R54 @req.acc.refuse.dot_in_prefix
  Scenario: A dot in the prefix is refused, because a dot separates the hierarchy
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req.x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req.x"
    And stderr contains "a.req.md"
    And stdout is empty
    And "requirements.toon" does not exist

  @R22 @R50 @req.acc.refuse.duplicate_id
  Scenario: Two requirements sharing an id inside one document are refused
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ## `req-x-8cda` — The system shall retain an accepted order
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req-x-8cda"
    And stderr contains "a.req.md"
    And "requirements.toon" does not exist

  @R22 @R50 @req.acc.refuse.duplicate_id
  Scenario: Two documents sharing an id are refused, and both are named
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And a document "b.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall retain an accepted order
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req-x-8cda"
    And stderr contains "a.req.md"
    And stderr contains "b.req.md"

  @R23 @R51 @req.acc.refuse.wrong_parent
  Scenario: A criterion under the wrong parent is refused, naming both parents
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-9zzz.1` The response carries the assigned order id.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req-x-9zzz.1"
    And stderr contains "req-x-9zzz"
    And stderr contains "req-x-8cda"

  @R15 @R31 @req.acc.refuse.wrong_parent
  Scenario: A relative marker on a criterion is refused, because the id must be greppable
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `.1` The response carries the assigned order id.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "a.req.md"

  @R15 @R31 @req.acc.refuse.wrong_parent
  Scenario: A criterion two levels deep is refused
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1.2` The response carries the assigned order id.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req-x-8cda.1.2"

  @R17 @R52 @req.acc.refuse.ordered_acceptance_list
  Scenario: An ordered acceptance list is refused, and the error explains why
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      1. `req-x-8cda.1` The response carries the assigned order id.
      2. `req-x-8cda.2` An order with no line item is rejected.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "a.req.md"
    And stderr contains "renumber"

  @R13 @R53 @req.acc.refuse.exempt_without_reason
  Scenario: An exempt requirement with no reason is refused
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order for seven years
      verification: exempt
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req-x-q11c"
    And stderr contains "verification-reason"

  @R13 @R53 @req.acc.refuse.exempt_without_reason
  Scenario: An exempt requirement with an empty reason is refused
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order for seven years
      verification: exempt
      verification-reason:
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req-x-q11c"

  @R13 @R31 @req.acc.refuse.exempt_without_reason
  Scenario: A requirement that is not exempt but carries a reason is refused
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      verification-reason: asserted by the quarterly retention audit
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req-x-8cda"
    And stderr contains "verification-reason"

  @R12 @R31 @req.acc.refuse.exempt_without_reason
  Scenario: A verification value outside the closed set is refused, naming the value
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      verification: manual
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "manual"

  @R11 @R31 @req.acc.refuse.exempt_without_reason
  Scenario: An attribute key outside the closed set is refused, naming the key
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order for seven years
      verifcation: exempt
      verification-reason: asserted by the quarterly retention audit
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "verifcation"

  @R31 @R8 @req.acc.refuse.dot_in_prefix
  Scenario: A document with no prefix in its frontmatter is unparseable
    Given a document "a.req.md" containing:
      """
      ---
      title: Order intake
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "prefix"
    And stderr contains "a.req.md"

  @R31 @R30 @req.acc.mint.is_all_or_nothing
  Scenario: A refusal in mint writes nothing and reports nothing on stdout
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req.x
      ---

      ## The system shall accept a submitted order
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 2
    And stdout is empty
    And stderr contains "req.x"
    And "a.req.md" is byte-unchanged
