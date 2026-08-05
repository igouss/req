Feature: generate — the projection is a function of the ids alone

  `req generate [<glob>] --out <path>` writes the TOON projection. Nothing in it
  moves when prose moves: the rows are sorted by id, the counts are the row counts,
  and `reason` is quoted because of where it sits, not because of what it holds.

  Ledger: R4 R7 R14 R24 R25 R26 R27 R28 R29 R43 R44 R45 R46 R47

  @R7 @R14 @R24 @R43 @req.acc.generate.matches_fixture
  Scenario: The normative fixture produces the normative projection, byte for byte
    Given the normative fixture at "order-intake.req.md"
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" matches the normative projection

  @R4 @R29 @R44 @req.acc.generate.is_byte_stable
  Scenario: Two consecutive runs are byte-identical
    Given the normative fixture at "order-intake.req.md"
    When I run req "generate --out requirements.toon"
    And I remember "requirements.toon"
    And I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" is byte-identical to what I remembered

  @R25 @R45 @req.acc.generate.order_is_derived
  Scenario: Shuffling the requirements in the source does not move a single byte
    Given a document "one.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-zzz9` — The system shall retain an accepted order

      ### Acceptance

      - `req-x-zzz9.1` A retrieval at day 2555 returns the order unchanged.

      ## `req-x-aaa1` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-aaa1.1` The response carries the assigned order id.
      """
    And a document "two.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-aaa1` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-aaa1.1` The response carries the assigned order id.

      ## `req-x-zzz9` — The system shall retain an accepted order

      ### Acceptance

      - `req-x-zzz9.1` A retrieval at day 2555 returns the order unchanged.
      """
    When I run req "generate one.req.md --out first.toon"
    And I run req "generate two.req.md --out second.toon"
    Then the exit code is 0
    And "first.toon" is byte-identical to "second.toon"
    And "first.toon" is:
      """
      format: 1
      requirements[2]{id,verification}:
        req-x-aaa1,test
        req-x-zzz9,test
      criteria[2]{id,requirement}:
        req-x-aaa1.1,req-x-aaa1
        req-x-zzz9.1,req-x-zzz9
      criteria_exempt[0]{id,requirement,reason}:
      """

  @R25 @R45 @req.acc.generate.order_is_derived
  Scenario: Child numbers order numerically, so .2 precedes .10
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.10` The order is retrievable by its id.
      - `req-x-8cda.2` An order with no line item is rejected.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" is:
      """
      format: 1
      requirements[1]{id,verification}:
        req-x-8cda,test
      criteria[2]{id,requirement}:
        req-x-8cda.2,req-x-8cda
        req-x-8cda.10,req-x-8cda
      criteria_exempt[0]{id,requirement,reason}:
      """

  @R24 @R26 @R27 @R47 @req.acc.generate.empty_tables_are_emitted
  Scenario: A document with no requirement still emits three empty tables
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      # Order intake

      Everything outside a requirement is invisible to the projection, including
      this paragraph and the heading above it.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" is:
      """
      format: 1
      requirements[0]{id,verification}:
      criteria[0]{id,requirement}:
      criteria_exempt[0]{id,requirement,reason}:
      """

  @R24 @R26 @R27 @R47 @req.acc.generate.empty_tables_are_emitted
  Scenario: A requirement with no acceptance list emits an empty criteria table
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" is:
      """
      format: 1
      requirements[1]{id,verification}:
        req-x-8cda,test
      criteria[0]{id,requirement}:
      criteria_exempt[0]{id,requirement,reason}:
      """

  @R26 @R27 @R47 @req.acc.generate.empty_tables_are_emitted
  Scenario: A document with no exempt requirement still emits the exempt table
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" is:
      """
      format: 1
      requirements[1]{id,verification}:
        req-x-8cda,test
      criteria[1]{id,requirement}:
        req-x-8cda.1,req-x-8cda
      criteria_exempt[0]{id,requirement,reason}:
      """

  @R26 @R27
  Scenario: Many rows in every table, each count equal to its rows
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - `req-x-8cda.2` An order with no line item is rejected.

      ## `req-x-q11c` — The system shall retain an accepted order for seven years
      verification: exempt
      verification-reason: asserted by the quarterly retention audit

      ### Acceptance

      - `req-x-q11c.1` A retrieval at day 2555 returns the order unchanged.
      - `req-x-q11c.2` A retrieval at day 2556 is permitted to fail.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" is:
      """
      format: 1
      requirements[2]{id,verification}:
        req-x-8cda,test
        req-x-q11c,exempt
      criteria[2]{id,requirement}:
        req-x-8cda.1,req-x-8cda
        req-x-8cda.2,req-x-8cda
      criteria_exempt[2]{id,requirement,reason}:
        req-x-q11c.1,req-x-q11c,"asserted by the quarterly retention audit"
        req-x-q11c.2,req-x-q11c,"asserted by the quarterly retention audit"
      """

  @R28 @R46 @req.acc.generate.reason_is_always_quoted
  Scenario: A reason with no special character is still quoted
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order for seven years
      verification: exempt
      verification-reason: no test can wait seven years

      ### Acceptance

      - `req-x-q11c.1` A retrieval at day 2555 returns the order unchanged.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" is:
      """
      format: 1
      requirements[1]{id,verification}:
        req-x-q11c,exempt
      criteria[0]{id,requirement}:
      criteria_exempt[1]{id,requirement,reason}:
        req-x-q11c.1,req-x-q11c,"no test can wait seven years"
      """

  @R28 @R46 @req.acc.generate.reason_is_always_quoted
  Scenario: A reason holding a comma and a quote round-trips with the quote doubled
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order for seven years
      verification: exempt
      verification-reason: asserted by the "quarterly" audit, not by a test

      ### Acceptance

      - `req-x-q11c.1` A retrieval at day 2555 returns the order unchanged.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" is:
      """
      format: 1
      requirements[1]{id,verification}:
        req-x-q11c,exempt
      criteria[0]{id,requirement}:
      criteria_exempt[1]{id,requirement,reason}:
        req-x-q11c.1,req-x-q11c,"asserted by the ""quarterly"" audit, not by a test"
      """

  @R14 @R29 @req.acc.generate.is_byte_stable
  Scenario: Changing prose changes nothing in the projection
    Given a document "one.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      An order arrives from the storefront as one message.

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      """
    And a document "two.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      Rewritten elaboration, three times as long, with a different meaning and a
      table below it.

      | field | note |
      | ----- | ---- |
      | id    | assigned |

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      """
    When I run req "generate one.req.md --out first.toon"
    And I run req "generate two.req.md --out second.toon"
    Then the exit code is 0
    And "first.toon" is byte-identical to "second.toon"
