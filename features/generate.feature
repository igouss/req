Feature: generate — the projection is a function of the ids and what each one says

  `req generate [<glob>] --out <path>` writes the TOON projection. Nothing in it
  moves when elaboration moves: the rows are sorted by id, the counts are the row
  counts, and `reason` is quoted because of where it sits, not because of what it
  holds. Each row carries a digest of its own statement, so a reworded requirement
  or criterion moves exactly one token.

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
      format: 3
      requirements[2]{id,kind,verification,claim,digest}:
        req-x-aaa1,requirement,test,none,f57d4fa9a8eed582
        req-x-zzz9,requirement,test,none,67d43ba315915a7b
      criteria[2]{id,requirement,digest}:
        req-x-aaa1.1,req-x-aaa1,f4d0fbd0769c0b12
        req-x-zzz9.1,req-x-zzz9,70d93a7b2e1b310a
      criteria_exempt[0]{id,requirement,digest,reason}:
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
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,f57d4fa9a8eed582
      criteria[2]{id,requirement,digest}:
        req-x-8cda.2,req-x-8cda,43d22c7dcb927214
        req-x-8cda.10,req-x-8cda,b15574a19e4dc9a2
      criteria_exempt[0]{id,requirement,digest,reason}:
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
      format: 3
      requirements[0]{id,kind,verification,claim,digest}:
      criteria[0]{id,requirement,digest}:
      criteria_exempt[0]{id,requirement,digest,reason}:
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
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,f57d4fa9a8eed582
      criteria[0]{id,requirement,digest}:
      criteria_exempt[0]{id,requirement,digest,reason}:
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
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,f57d4fa9a8eed582
      criteria[1]{id,requirement,digest}:
        req-x-8cda.1,req-x-8cda,f4d0fbd0769c0b12
      criteria_exempt[0]{id,requirement,digest,reason}:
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
      format: 3
      requirements[2]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,f57d4fa9a8eed582
        req-x-q11c,requirement,exempt,none,7a146bf033bbecf5
      criteria[2]{id,requirement,digest}:
        req-x-8cda.1,req-x-8cda,f4d0fbd0769c0b12
        req-x-8cda.2,req-x-8cda,43d22c7dcb927214
      criteria_exempt[2]{id,requirement,digest,reason}:
        req-x-q11c.1,req-x-q11c,70d93a7b2e1b310a,"asserted by the quarterly retention audit"
        req-x-q11c.2,req-x-q11c,6b7b3425e65cf289,"asserted by the quarterly retention audit"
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
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-q11c,requirement,exempt,none,7a146bf033bbecf5
      criteria[0]{id,requirement,digest}:
      criteria_exempt[1]{id,requirement,digest,reason}:
        req-x-q11c.1,req-x-q11c,70d93a7b2e1b310a,"no test can wait seven years"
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
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-q11c,requirement,exempt,none,7a146bf033bbecf5
      criteria[0]{id,requirement,digest}:
      criteria_exempt[1]{id,requirement,digest,reason}:
        req-x-q11c.1,req-x-q11c,70d93a7b2e1b310a,"asserted by the ""quarterly"" audit, not by a test"
      """

  @R14 @R29 @req.acc.generate.is_byte_stable @req.acc.generate.digest_ignores_layout
  Scenario: Changing elaboration changes nothing in the projection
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

  @req.acc.generate.digest_follows_the_statement
  Scenario: A reworded criterion moves its own digest and nothing else
    Given a document "one.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - `req-x-8cda.2` An order with no line item is rejected.
      """
    And a document "two.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - `req-x-8cda.2` An order with no line item is accepted.
      """
    When I run req "generate one.req.md --out first.toon"
    And I run req "generate two.req.md --out second.toon"
    Then the exit code is 0
    And "first.toon" is:
      """
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,f57d4fa9a8eed582
      criteria[2]{id,requirement,digest}:
        req-x-8cda.1,req-x-8cda,f4d0fbd0769c0b12
        req-x-8cda.2,req-x-8cda,43d22c7dcb927214
      criteria_exempt[0]{id,requirement,digest,reason}:
      """
    And "second.toon" is:
      """
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,f57d4fa9a8eed582
      criteria[2]{id,requirement,digest}:
        req-x-8cda.1,req-x-8cda,f4d0fbd0769c0b12
        req-x-8cda.2,req-x-8cda,d106ee24be0bc86d
      criteria_exempt[0]{id,requirement,digest,reason}:
      """

  @req.acc.generate.digest_follows_the_statement
  Scenario: A reworded requirement moves its own digest and leaves its criteria alone
    Given a document "one.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - `req-x-8cda.2` An order with no line item is rejected.
      """
    And a document "two.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order within one second

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - `req-x-8cda.2` An order with no line item is rejected.
      """
    When I run req "generate one.req.md --out first.toon"
    And I run req "generate two.req.md --out second.toon"
    Then the exit code is 0
    And "first.toon" is:
      """
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,f57d4fa9a8eed582
      criteria[2]{id,requirement,digest}:
        req-x-8cda.1,req-x-8cda,f4d0fbd0769c0b12
        req-x-8cda.2,req-x-8cda,43d22c7dcb927214
      criteria_exempt[0]{id,requirement,digest,reason}:
      """
    And "second.toon" is:
      """
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,959c883bbf33b3cd
      criteria[2]{id,requirement,digest}:
        req-x-8cda.1,req-x-8cda,f4d0fbd0769c0b12
        req-x-8cda.2,req-x-8cda,43d22c7dcb927214
      criteria_exempt[0]{id,requirement,digest,reason}:
      """

  @req.acc.generate.digest_ignores_layout
  Scenario: Re-wrapping a statement and marking a word for emphasis moves nothing
    Given a document "one.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - `req-x-8cda.2` An order with no line item is rejected.
      """
    And a document "two.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda`   —  The system shall accept a *submitted* order

      ### Acceptance

      - `req-x-8cda.1` The response carries
        the **assigned** order id.
      - `req-x-8cda.2` An order with no line item is `rejected`.
      """
    When I run req "generate one.req.md --out first.toon"
    And I run req "generate two.req.md --out second.toon"
    Then the exit code is 0
    And "first.toon" is byte-identical to "second.toon"
