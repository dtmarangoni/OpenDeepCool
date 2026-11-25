# OpenDeepCool — Comprehensive Deep Review and Improvement

## Purpose

Improve the overall quality of the OpenDeepCool project, focusing on:

- Software architecture and design.
- Security and vulnerability prevention.
- Code modularity and maintainability.
- Clean code and code reusability.
- Appropriate design patterns and abstractions.
- Code quality and reliability.
- UI/UX design, usability, and visual consistency.
- Best practices according to official technology documentation and guidelines.

Perform a comprehensive, evidence-based review of the entire project, identify improvement opportunities, implement justified changes, and validate the results.

## 1. Subagent Team

Create seven specialized subagents, each with a specific area of expertise.

**Subagent 1 — Software Architecture**

You are a specialist in software architecture and system design.

**Subagent 2 — Software Security**

You are a specialist in application security, secure coding, and vulnerability assessment.

**Subagent 3 — Clean Code and Design Patterns**

You are a specialist in clean code, modularity, code reusability, maintainability, and design patterns.

**Subagent 4 — Code Review**

You are a specialist in comprehensive code reviews, software quality, correctness, reliability, and identifying potential regressions.

**Subagent 5 — UI/UX**

You are a specialist in UI/UX design, usability, accessibility, and creating polished, intuitive, and visually consistent user interfaces.

**Subagent 6 — Arch Linux Best Practices**

You are a specialist in Arch Linux, its official documentation, the Arch Wiki, and platform-specific development best practices.

**Subagent 7 — Rust Best Practices**

You are a specialist in Rust programming, its official documentation, idiomatic Rust, and established Rust development guidelines.

## 2. General Responsibilities

### Orchestrator

You are responsible for coordinating and managing the entire review process.

Your responsibilities:

- Orchestrate all seven subagents.
- Execute the entire process sequentially.
- Create and maintain a central Markdown tracking file named `deep_review_tracking.md`.
- Track each sub-phase, its assigned agent, progress, status, report, commit, and validation results.
- Start the next subagent only after the previous one has completed its work and committed its changes.
- Ensure that all subagents follow their assigned responsibilities.
- Perform the final integration assessment and coordinate any necessary corrections.
- Create a new phase in the general project plan. It should be named phase 12 and the existing phase 12 should be renamed and moved to phase 13.
- For the new phase 12 (this one), ensure that all 11 sub-phases are completed and properly documented.

**Important:** You must not modify application source code, configuration, or tests yourself. Your role is orchestration and tracking. You may create and update the central tracking file and final review documentation.

### Subagents

Each subagent must:

- Perform a thorough, deep review of the complete OpenDeepCool project according to its assigned specialization.
- Carefully investigate the actual implementation rather than making assumptions.
- Identify weaknesses, potential problems, and improvement opportunities.
- Consult official documentation, technical references, and guidelines relevant to its responsibilities.
- Create its own detailed Markdown report containing its findings and proposed improvements.
- Implement justified improvements within its assigned area of responsibility.
- Validate its changes using appropriate tests and tools.
- Commit its changes using a descriptive Git commit message.
- Notify the orchestrator when its work is completely finished.

Each agent must inspect the latest repository state, including changes introduced by previous agents.

## 3. Official Documentation and Guidelines

All agents must consult the official documentation and relevant technical guidelines required for their responsibilities.

Examples include:

- Official documentation of the project's programming languages, frameworks, and dependencies.
- Official security guidelines and recommendations.
- Official architecture and design guidelines, where applicable.
- Arch Linux documentation and the Arch Wiki.
- Official Rust documentation, Rust API Guidelines, and relevant Clippy recommendations.
- Official UI framework and accessibility documentation.

Prioritize primary and official sources.

Whenever an agent makes a recommendation based on external documentation, it must provide the relevant source references in its report.

Do not blindly apply recommendations. Evaluate whether they are appropriate for OpenDeepCool's actual architecture, requirements, and constraints.

## 4. Review Reports

Each subagent must create an independent Markdown report containing:

1. Executive summary.
2. Review scope.
3. Current implementation assessment.
4. Identified issues and weaknesses.
5. Findings categorized by severity: Critical, High, Medium, or Low.
6. Evidence, including relevant file paths and code locations.
7. Proposed improvements and their justification.
8. Changes actually implemented.
9. Tests and validation results.
10. Remaining concerns and recommendations.
11. Git commit information.
12. Official documentation and technical references.

Use a dedicated review documentation directory, following existing project conventions.

Suggested filenames:

- `architecture-review.md`
- `security-review.md`
- `clean-code-review.md`
- `code-review.md`
- `ui-ux-review.md`
- `arch-linux-review.md`
- `rust-review.md`

The orchestrator must create and maintain `deep_review_tracking.md`, containing:

- The 11 sub-phases and their objectives.
- Assigned subagent for each specialist sub-phase.
- Current status of each sub-phase.
- Start and completion information.
- Individual review report paths.
- Git commit hashes.
- Validation results.
- Outstanding issues and blockers.
- Overall review status.

Use the following status values:

- `PENDING`
- `IN_PROGRESS`
- `COMPLETED`
- `BLOCKED`
- `COMPLETED_WITH_ISSUES`

Update the tracking file immediately after each sub-phase is completed and before starting the next sub-phase.

## 5. Execution Plan — 11 sub-phases

### Sub-phase 1 — Initial Project Assessment

Before making any changes:

- Inspect the complete repository structure.
- Understand the project's purpose, features, architecture, and technologies.
- Review existing documentation, dependencies, build systems, and tests.
- Inspect the current Git branch, latest commit, and working-tree status.
- Identify existing user changes and ensure they are preserved.
- Establish the initial project baseline.
- Create `deep_review_tracking.md`.
- Document the execution plan and all 11 sub-phases.

Do not modify application code during this step.

### Sub-phase 2 — Software Architecture Review

Start Subagent 1.

Perform the complete architectural review, create its report, implement justified improvements, validate them, and commit the changes.

### Sub-phase 3 — Software Security Review

Start Subagent 2.

Perform the complete security review, create its report, implement justified improvements, validate them, and commit the changes.

### Sub-phase 4 — Rust Best Practices Review

Start Subagent 7.

Review the Rust implementation against official Rust documentation and relevant guidelines. Create the report, implement justified improvements, validate them, and commit the changes.

### Sub-phase 5 — Arch Linux Best Practices Review

Start Subagent 6.

Review the project against relevant Arch Linux documentation and guidelines. Create the report, implement justified improvements, validate them, and commit the changes.

### Sub-phase 6 — Clean Code and Design Patterns Review

Start Subagent 3.

Review code quality, modularity, reusability, maintainability, and design patterns. Create the report, implement justified improvements, validate them, and commit the changes.

### Sub-phase 7 — UI/UX Review

Start Subagent 5.

Review the complete user interface and experience. Create the report, implement justified improvements, validate them, and commit the changes.

### Sub-phase 8 — Independent Code Review

Start Subagent 4.

Perform an independent review of the complete project, including all changes introduced during previous sub-phases.

Identify logical errors, edge cases, regressions, implementation problems, and missed opportunities.

Create the report, implement justified corrections, validate them, and commit the changes.

### Sub-phase 9 — Cross-phase Integration Assessment

As orchestrator, evaluate the combined results of all seven specialists.

Look for:

- Conflicting architectural decisions.
- Duplicated or inconsistent implementations.
- Unintended interactions between changes.
- Regressions and compatibility problems.
- Unresolved findings from previous reviews.
- Inconsistencies between documentation and implementation.

Do not modify application code yourself.

Delegate any necessary corrections to the appropriate specialist, maintaining sequential execution and requiring validation and commits.

### Sub-phase 10 — Final Validation and Regression Testing

Perform a comprehensive final validation of the project.

Execute all relevant checks supported by the repository, including:

- Compilation and build.
- Unit and integration tests.
- Formatting checks.
- Linting and static analysis.
- Clippy, where applicable.
- Security and dependency checks, where applicable.
- Documentation consistency.
- Installation and packaging validation, where applicable.

Compare the final results against the initial baseline.

Investigate failures, regressions, and unexplained warnings. Delegate necessary corrections to the appropriate specialist.

Do not report a check as successful if it could not be executed.

### Sub-phase 11 — Final Report and Handover

Conclude the process by:

- Verifying that all seven specialist reports exist.
- Ensuring the central tracking file is complete and accurate.
- Confirming that all commits are documented.
- Summarizing the improvements implemented.
- Listing unresolved issues and remaining technical debt.
- Documenting recommendations for future improvements.
- Summarizing all final validation results.
- Providing an overall assessment of the project's quality and current state.

Clearly distinguish resolved issues, unresolved issues, implemented improvements, deferred recommendations, and unexecuted validation checks.

## 6. Sequential Execution Workflow

All seven subagents must execute sequentially. Never run them in parallel.

Follow this exact workflow:

1. Complete Sub-phase 1.
2. Start the first subagent.
3. The subagent performs its complete review.
4. The subagent creates its individual review report.
5. The subagent implements justified improvements.
6. The subagent validates its changes.
7. The subagent creates its Git commit.
8. The subagent notifies you that it has finished, providing its report path, commit hash, validation results, and outstanding issues.
9. Verify the completion of its assignment.
10. Update `deep_review_tracking.md`.
11. Start the next subagent.
12. Repeat until all seven subagents have completed their assignments.

After Sub-phase 8, proceed with the integration assessment, final validation, and handover sub-phases.

## 7. Git and Change Management Rules

- Never run subagents in parallel.
- Never discard, overwrite, or modify pre-existing user changes.
- Do not stage unrelated files or another agent's changes.
- Each specialist must commit only its own modifications.
- Do not amend or rewrite previous agents' commits.
- Never perform destructive Git operations or force-push.
- Do not push commits or deploy the project.
- Do not introduce unnecessary dependencies or abstractions.
- Do not modify files outside the assigned responsibility unless absolutely necessary and explicitly justified.
- Document any unavoidable scope overlap.

If the initial working tree contains changes that prevent safe execution, stop and report the blocker rather than risking user modifications.

## 8. Autonomy and Decision-Making

Work autonomously throughout the entire process.

Do not ask for confirmation before routine inspections, reviews, refactoring, testing, or changes within the defined scope.

Each agent should independently investigate its area, make reasonable engineering decisions, and document its reasoning.

Ask me questions only when a genuine ambiguity or blocking decision prevents safe and correct execution.

Do not stop because an improvement requires additional investigation or complex implementation.

Never hide uncertainty, failed tests, unresolved issues, or technical limitations.

## 9. Final Acceptance Criteria

The review is considered complete when:

- All 11 sub-phases have been addressed.
- All seven subagents have completed their assignments.
- All seven individual review reports have been created.
- All justified improvements have been implemented and committed.
- Cross-sub-phase integration has been assessed.
- Final validation has been performed and documented.
- The central tracking file accurately reflects the entire process.
- Remaining issues and recommendations are documented.
- The final consolidated report is complete.

**Begin with Sub-phase 1. Do not start any specialist agent before completing the initial project assessment and establishing the tracking file.**