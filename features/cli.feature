Feature: the shell — which files are read, and which stream carries what

  The default glob is `**/*.req.md` under the invocation directory. There is no
  `--root` and no upward search. Findings and errors go to stderr, the verdict line
  and any json go to stdout, and nothing but a clean run exits 0.

  Ledger: R6 R30

  @R6 @R26 @R27 @req.acc.generate.empty_tables_are_emitted
  Scenario: No matching document projects three empty tables
    Given a file "notes.md" containing:
      """
      A note that is not a requirements document.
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

  @R6 @req.acc.generate.matches_fixture
  Scenario: One matching document at the invocation directory is read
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

  @R6 @req.acc.generate.matches_fixture
  Scenario: Many matching documents are read, including nested ones
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And a document "sub/b.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" contains "req-x-8cda,requirement,test,none"
    And "requirements.toon" contains "req-x-q11c,requirement,test,none"

  @R6 @req.acc.generate.matches_fixture
  Scenario: A file that is not a `.req.md` is invisible
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And a file "notes.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order
      """
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "requirements.toon" does not contain "req-x-q11c"

  @R6 @req.acc.mint.registry_is_the_full_set
  Scenario: There is no upward search out of the invocation directory
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And a document "sub/b.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order
      """
    And the working directory is "sub"
    When I run req "generate --out requirements.toon"
    Then the exit code is 0
    And "sub/requirements.toon" contains "req-x-q11c,requirement,test,none"
    And "sub/requirements.toon" does not contain "req-x-8cda"

  @R30
  Scenario: An unknown flag is a tool error and says nothing on stdout
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    When I run req "generate --root . --out requirements.toon"
    Then the exit code is 2
    And stdout is empty
    And stderr contains "--root"
    And "requirements.toon" does not exist

  @R30 @req.acc.generate.matches_fixture
  Scenario: The json verdict of a clean generate goes to stdout
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    When I run req "generate --out requirements.toon --format json"
    Then the exit code is 0
    And stdout has the json field "mode" with value "generate"
    And stdout has the json number "exit" with value 0
    And stderr is empty

  @R30 @req.acc.mint.assigns_only_to_unminted
  Scenario: The json verdict of a mint goes to stdout
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a submitted order
      """
    And the id registry records every id in the documents
    When I run req "mint --format json"
    Then the exit code is 0
    And stdout has the json field "mode" with value "mint"
    And stdout has the json number "exit" with value 0
    And stderr is empty

  @R6 @R30 @req.acc.mint.assigns_only_to_unminted
  Scenario: A mint run with no matching document is clean and silent on stderr
    Given a file "notes.md" containing:
      """
      A note that is not a requirements document.
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And stderr is empty
