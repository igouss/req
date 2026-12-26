Feature: the id registry — every id ever issued, merged with the documents

  `.req/ids/` holds one record per id ever issued in the workspace, committed with
  the documents. `req init` creates it and records every id the documents already
  carry. `mint` reads it so a retired id is never issued again, and writes a record
  for every id it issues. Agents mint on branches: two branches that issue different
  ids merge cleanly, and two that issue the same id conflict on that id's record, so
  the collision is caught at the merge instead of after it.

  @req.acc.init.creates_registry
  Scenario: init creates the registry and records every id already in the documents
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      """
    And a document "sub/b.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order
      """
    When I run req "init"
    Then the exit code is 0
    And stdout contains "created, 3 ids recorded"
    And the id registry holds 3 records
    And the id registry records every id in "a.req.md"
    And the id registry records every id in "sub/b.req.md"
    And ".req/ids/req-x-8cda" is:
      """
      id: req-x-8cda
      document: a.req.md
      minted: before-registry
      """
    And "a.req.md" is byte-unchanged

  @req.acc.init.creates_registry
  Scenario: init in a workspace with no documents creates an empty registry
    When I run req "--init"
    Then the exit code is 0
    And the id registry holds 0 records
    And stdout contains "created, 0 ids recorded"

  @req.acc.init.is_idempotent
  Scenario: A second init records nothing and rewrites nothing
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And the id registry records every id in the documents
    And the id registry also records "req-x-zz9q", retired from "gone.req.md"
    When I run req "init"
    Then the exit code is 0
    And stdout contains "already there, 0 ids recorded"
    And the id registry holds 2 records
    And ".req/ids/req-x-8cda" is byte-unchanged
    And ".req/ids/req-x-zz9q" is byte-unchanged

  @req.acc.registry.required
  Scenario: mint without a registry is a tool error that names init and writes nothing
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a submitted order
      """
    When I run req "mint"
    Then the exit code is 2
    And stderr contains "req init"
    And stdout is empty
    And "a.req.md" is byte-unchanged
    And ".req" does not exist

  @req.acc.registry.required
  Scenario: check without a registry is a tool error, never a clean run
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And a file "requirements.toon" containing:
      """
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,f57d4fa9a8eed582
      criteria[0]{id,requirement,digest}:
      criteria_exempt[0]{id,requirement,digest,reason}:
      """
    When I run req "check --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req init"

  @req.acc.mint.records_every_id
  Scenario: Every id a mint issues gets its record in the same run
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## The system shall accept a submitted order

      ### Acceptance

      - The response carries the assigned order id.
      - An order with no line item is rejected.
      """
    And the id registry records every id in the documents
    When I run req "mint"
    Then the exit code is 0
    And the id registry holds 3 records
    And the id registry records every id in "a.req.md"

  @req.acc.mint.retired_ids_stay_retired
  Scenario: A criterion deleted from its document keeps its number
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ### Acceptance

      - `req-x-8cda.1` The response carries the assigned order id.
      - `req-x-8cda.2` An order with no line item is rejected.
      - The order is retrievable by its id.
      """
    And the id registry records every id in the documents
    And the id registry also records "req-x-8cda.3", retired from "a.req.md"
    When I run req "mint"
    Then the exit code is 0
    And "a.req.md" contains "`req-x-8cda.4` The order is retrievable by its id."
    And "a.req.md" does not contain "`req-x-8cda.3`"

  @req.acc.refuse.unrecorded_id
  Scenario: check refuses a document id the registry lacks, so a lost record cannot reach main
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order
      """
    And the id registry also records "req-x-q11c", retired from "a.req.md"
    And a file "requirements.toon" containing:
      """
      format: 3
      requirements[1]{id,kind,verification,claim,digest}:
        req-x-8cda,requirement,test,none,f57d4fa9a8eed582
      criteria[0]{id,requirement,digest}:
      criteria_exempt[0]{id,requirement,digest,reason}:
      """
    When I run req "check --out requirements.toon"
    Then the exit code is 2
    And stderr contains "req-x-8cda"
    And stderr contains "not in the id registry"
    And stdout is empty

  @req.acc.refuse.unrecorded_id
  Scenario: A record lost in a merge is named before anything is minted
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ## The system shall reject an order with no line item
      """
    And a document "b.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-q11c` — The system shall retain an accepted order
      """
    And the id registry also records "req-x-8cda", retired from "a.req.md"
    When I run req "mint a.req.md"
    Then the exit code is 2
    And stderr contains "req-x-q11c"
    And stderr contains "b.req.md"
    And stdout is empty
    And "a.req.md" is byte-unchanged
    And the id registry holds 1 records

  @req.acc.refuse.registry_conflict
  Scenario: A record holding merge-conflict markers refuses mint before anything is written
    Given a document "a.req.md" containing:
      """
      ---
      prefix: req-x
      ---

      ## `req-x-8cda` — The system shall accept a submitted order

      ## The system shall reject an order with no line item
      """
    And the id registry records every id in the documents
    And a file ".req/ids/req-x-8cda.2" containing:
      """
      <<<<<<< HEAD
      id: req-x-8cda.2
      document: a.req.md
      minted: 2026-07-10T12:00:00.000000001Z
      =======
      id: req-x-8cda.2
      document: a.req.md
      minted: 2026-07-10T12:00:00.000000002Z
      >>>>>>> left
      """
    When I run req "mint"
    Then the exit code is 2
    And stderr contains "req-x-8cda.2"
    And stderr contains "conflict"
    And stdout is empty
    And "a.req.md" is byte-unchanged

  @req.acc.merge.distinct_ids_merge_cleanly
  Scenario: Two branches that mint different ids merge with no conflict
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

      ## `req-x-q11c` — The system shall retain an accepted order
      """
    And the id registry records every id in the documents
    And a git repository holding every file, committed on "main"
    When I run git "checkout -q -b left"
    And I append to "a.req.md":
      """

      ## The system shall reject an order with no line item
      """
    And I run req "mint"
    And I commit everything as "left"
    And I run git "checkout -q main"
    And I run git "checkout -q -b right"
    And I append to "b.req.md":
      """

      ## The system shall delete an order after seven years
      """
    And I run req "mint"
    And I commit everything as "right"
    And I run git "merge -q --no-edit left"
    Then the last git command exits 0
    And the id registry holds 4 records
    And the id registry records every id in "a.req.md"
    And the id registry records every id in "b.req.md"
    When I run req "generate --out requirements.toon"
    And I run req "check --out requirements.toon"
    Then the exit code is 0

  @req.acc.merge.same_id_conflicts
  Scenario: Two branches that mint the same id conflict on its record, and req refuses until it is resolved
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
    And a git repository holding every file, committed on "main"
    When I run git "checkout -q -b left"
    And I append to "a.req.md":
      """
      - An order with no line item is rejected.
      """
    And I run req "mint"
    And I commit everything as "left"
    And I run git "checkout -q main"
    And I run git "checkout -q -b right"
    And I append to "a.req.md":
      """
      - The order is retrievable by its id.
      """
    And I run req "mint"
    And I commit everything as "right"
    And I run git "merge -q --no-edit left"
    Then the last git command exits 1
    And ".req/ids/req-x-8cda.2" contains "<<<<<<<"
    When I run req "mint"
    Then the exit code is 2
    And stderr contains "req-x-8cda.2"
    And stderr contains "conflict"
