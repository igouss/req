Feature: the document — what counts as a requirement, and what is only prose

  A requirement is an `##` heading whose first inline element is a code span. The
  attributes are the `key: value` lines immediately under it, with no blank line in
  between; anything past that gap is prose, and prose is never projected.

  Ledger: R8 R10 R11 R14 R15

  @R11 @R14 @req.acc.generate.matches_fixture
  Scenario: A requirement with no attribute is verified by test
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" contains "req-x-8cda,requirement,test,none"

  @R11 @req.acc.generate.matches_fixture
  Scenario: A requirement with one attribute states the default explicitly
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      verification: test
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" contains "req-x-8cda,requirement,test,none"

  @R11 @req.acc.generate.reason_is_always_quoted
  Scenario: A requirement with both attributes is exempt with its reason
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order for seven years
      verification: exempt
      verification-reason: no test can wait seven years
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" contains "req-x-q11c,requirement,exempt,none"

  @R11 @R14 @req.acc.generate.matches_fixture
  Scenario: A key-looking line after a blank line is prose, not an attribute
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      verification: exempt
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" contains "req-x-8cda,requirement,test,none"
    And "requirements.toon" contains "criteria_exempt[0]{id,requirement,digest,reason}:"

  @R10 @req.acc.mint.assigns_only_to_unminted
  Scenario: A code span that is not the first inline element leaves the heading unminted
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a `submitted` order
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And every requirement in "a.req.md" carries an id
    And "a.req.md" contains "`submitted`"

  @R10 @req.acc.generate.matches_fixture
  Scenario: A heading that is not an `##` heading is not a requirement
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      # `req-x-aaa1` Order intake

      ### `req-x-zzz9` A sub-heading that is not an acceptance list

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

  @R8 @req.acc.refuse.dot_in_prefix
  Scenario: A prefix that hashid will not parse is refused
    Given a document "a.req.md" containing:
      """
      ---
      prefix: Order Intake
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "Order Intake"

  @R15 @req.acc.generate.matches_fixture
  Scenario: Every cited criterion id is literally present in the source
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - `req-x-8cda.2` An order with no line item is rejected.
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "a.req.md" contains "req-x-8cda.1"
    And "a.req.md" contains "req-x-8cda.2"
    And "requirements.toon" contains "req-x-8cda.1,req-x-8cda"

  @R11 @req.acc.generate.matches_fixture
  Scenario: A requirement declares kind and claim attributes projected into format 3
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall preserve every balance invariant
      kind: invariant
      claim: proof
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" contains "req-x-8cda,invariant,test,proof"

  @R11 @req.acc.refuse.unknown_kind
  Scenario: A kind value outside the closed set is refused
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept an order
      kind: epic
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "epic"

  @R11 @req.acc.refuse.unknown_claim
  Scenario: A claim value outside the closed set is refused
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept an order
      claim: vibes
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 2
    And stderr contains "vibes"
