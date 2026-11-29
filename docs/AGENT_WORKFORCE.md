# Codex work assignment register

Role-based ownership, not a claim that agents have been launched. Every role follows AGENTS.md and in-house dependency policy. No external repository access or third-party code imports. Public standards may be read as technical specifications, not downloaded code. The maintainer controls exceptions and release. Agents may work in parallel only on nonoverlapping paths after prerequisites and interfaces are accepted.

| Role | Pass ownership | Scope | Independent handoff |
|---|---|---|---|
| Platform | P01 | build, Cargo graph, offline tooling | QA verifies clean-cache/isolated execution |
| Desktop | P02,P05 | native adapter/UI, interaction, integration | UX/QA actual Linux checks |
| Format | P03 | bounded message parsing/encoding | QA/Security negative fixtures |
| Storage | P04,P10 | durable mail, search, rules/archive | QA recovery, privacy review |
| Security | P06 | approved crypto/TLS/keyring/HTTPS boundary | independent security reviewer |
| Protocol | P07,P08 | IMAP and SMTP state machines | QA/Security loopback tests |
| Integration | P09 | authorized provider adapters | QA/Security provider evidence |
| Groupware | P11 | contacts, calendar/tasks | QA/UX fixture and runtime review |
| Release | P12 | package, evidence, cost/resource baseline | maintainer approval |
| Code reviewer | all | inspect diffs, standards, defects | independent review note |
| QA | all | test execution, regression, gate evidence | no implementation self-certification |
| Maintainer | all | scope, ADR approvals, release/rollback | acceptance record |

## Dispatch protocol

Each Codex task names pass/subpass, exact baseline, role, approved dependencies, allowed paths, prerequisites, test IDs, deliverable, rollback and evidence path. Select first ready pass and keep work in progress limited to one per workstream. Do not begin a dependent integration early. A security design review may run in parallel with independent parser/UI design, but no unapproved system integration. If a gate fails, log defect and owner; select independent ready work only if no conflict. If execution unavailable, produce review/design evidence and mark runtime PENDING. Do not claim an agent tested a change without output.

P01 is accepted; retain its pre-provisioned, isolated offline build/test evidence. The independent next implementation workstreams are P02 (approved GTK4 C ABI only; actual Linux runtime and accessibility still required) and P03 (bounded parser). P06 requires separate security exception approval. Select the next unaccepted subpass from STATUS and GATE_REGISTER.tsv. Use evidence/templates/PASS.md.
