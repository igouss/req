Feature: check — the committed projection is compared, never repaired

  `req check [<glob>] --out <path>` regenerates in memory and byte-compares against
  the committed file. Drift is a finding (exit 1) with a unified diff on stderr; a
  missing committed file is a tool error (exit 2), never a silent first run. `check`
  writes nothing, ever.

  Ledger: R5 R30 R48 R49

  @R5 @R30 @req.acc.check.detects_drift
  Scenario: A committed projection that agrees is clean
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      """
    And a file "requirements.toon" containing:
      """
      format: 1
      requirements[1]{id,verification}:
        req-x-8cda,test
      criteria[1]{id,requirement}:
        req-x-8cda.1,req-x-8cda
      criteria_exempt[0]{id,requirement,reason}:
      """
    And the id registry records every id in the documents
    When I run req "check --out requirements.toon"
    Then the exit code is 0
    And stderr is empty
    And stdout is not empty
    And "requirements.toon" is byte-unchanged

  @R5 @R30 @R48 @req.acc.check.detects_drift
  Scenario: One mutated id is a finding, named in the diff on stderr
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      """
    And a file "requirements.toon" containing:
      """
      format: 1
      requirements[1]{id,verification}:
        req-x-8cda,test
      criteria[1]{id,requirement}:
        req-x-8cda.9,req-x-8cda
      criteria_exempt[0]{id,requirement,reason}:
      """
    And the id registry records every id in the documents
    When I run req "check --out requirements.toon"
    Then the exit code is 1
    And stderr contains "req-x-8cda.9"
    And stderr contains "req-x-8cda.1"
    And "requirements.toon" is byte-unchanged

  @R5 @R48 @req.acc.check.detects_drift
  Scenario: Two mutated rows are both named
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
    And a file "requirements.toon" containing:
      """
      format: 1
      requirements[1]{id,verification}:
        req-x-8cda,test
      criteria[2]{id,requirement}:
        req-x-8cda.7,req-x-8cda
        req-x-8cda.8,req-x-8cda
      criteria_exempt[0]{id,requirement,reason}:
      """
    And the id registry records every id in the documents
    When I run req "check --out requirements.toon"
    Then the exit code is 1
    And stderr contains "req-x-8cda.7"
    And stderr contains "req-x-8cda.8"

  @R49 @req.acc.check.missing_projection_is_error
  Scenario: A missing committed projection is a tool error, not a first run
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And the id registry records every id in the documents
    When I run req "check --out requirements.toon"
    Then the exit code is 2
    And stderr contains "requirements.toon"
    And "requirements.toon" does not exist

  @R30 @req.acc.check.detects_drift
  Scenario: The json verdict for drift goes to stdout while the diff goes to stderr
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And a file "requirements.toon" containing:
      """
      format: 1
      requirements[1]{id,verification}:
        req-x-9zzz,test
      criteria[0]{id,requirement}:
      criteria_exempt[0]{id,requirement,reason}:
      """
    And the id registry records every id in the documents
    When I run req "check --out requirements.toon --format json"
    Then the exit code is 1
    And stdout has the json field "mode" with value "check"
    And stdout has the json number "exit" with value 1
    And stderr contains "req-x-9zzz"
