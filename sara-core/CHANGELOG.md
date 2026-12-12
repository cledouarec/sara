# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.12.7](https://github.com/cledouarec/sara/compare/sara-core-v0.12.6...sara-core-v0.12.7) - 2026-12-12

### Added

- *(parser)* re-export extract_frontmatter (by @yasunori0418)

### Contributors

* @yasunori0418

## [0.12.0](https://github.com/cledouarec/sara/compare/sara-core-v0.11.3...sara-core-v0.12.0) - 2026-11-02

### Added

- *(edit)* [**breaking**] report and serialize edit results (by @cledouarec)
- *(init)* [**breaking**] read inputs and report results as JSON (by @cledouarec)
- *(graph)* add in-memory item search (by @cledouarec)
- *(graph)* add impact analysis (by @cledouarec)
- *(graph)* add a breadth-first reach over traceability links (by @cledouarec)
- *(graph)* [**breaking**] return direct relationships as relation groups (by @cledouarec)
- *(core)* [**breaking**] serialize items as their client JSON (by @cledouarec)
- *(core)* [**breaking**] serialize validation results (by @cledouarec)
- *(core)* derive JSON Schemas of RelationDirection and Severity (by @cledouarec)
- *(edit)* [**breaking**] accept relations the item already declares (by @cledouarec)
- *(core)* read an item's markdown body (by @cledouarec)
- *(parser)* patch top-level frontmatter entries in place (by @cledouarec)

### Changed

- *(repository)* define which files are items in one place (by @cledouarec)
- *(core)* move the check pipeline into service::check_items (by @cledouarec)

### Fixed

- *(init)* keep the line endings of a CRLF file (by @cledouarec)
- *(init)* refuse to write an item sara cannot read back (by @cledouarec)
- *(init)* create new item files exclusively (by @cledouarec)
- *(edit)* [**breaking**] rewrite only the edited frontmatter keys (by @cledouarec)
- *(validation)* count checked items once when merging reports (by @cledouarec)
- *(graph)* list each neighbor once during traversal (by @cledouarec)

### Contributors

* @cledouarec

## [0.11.0](https://github.com/cledouarec/sara/compare/sara-core-v0.10.1...sara-core-v0.11.0) - 2026-09-17

### Added

- *(query)* add a mermaid output format (by @cledouarec)

### Fixed

- *(query)* show a shared ancestor under each of its parents (by @cledouarec)

### Contributors

* @cledouarec

## [0.10.0](https://github.com/cledouarec/sara/compare/sara-core-v0.9.4...sara-core-v0.10.0) - 2026-08-13

### Added

- [**breaking**] fail the diff instead of comparing the working tree with itself (by @cledouarec) - #118
- [**breaking**] warn instead of blocking when no parent item exists (by @cledouarec) - #118
- query the graph for a type's missing parent (by @cledouarec) - #118
- [**breaking**] drive identifier generation from id_format templates (by @cledouarec) - #118

### Fixed

- *(init)* [**breaking**] reject an identifier already used instead of duplicating it (by @cledouarec)
- [**breaking**] surface skipped files in sara diff (by @cledouarec) - #118
- report skipped files once instead of logging them twice (by @cledouarec) - #118
- *(init)* suggest the next unused id in non-interactive mode (by @mosaan)

### Contributors

* @cledouarec
* @mosaan

## [0.9.3](https://github.com/cledouarec/sara/compare/sara-core-v0.9.2...sara-core-v0.9.3) - 2026-08-01

### Build

- bump the all-dependencies group across 1 directory with 7 updates (by @dependabot[bot]) - #116

### Contributors

* @dependabot[bot]

## [0.9.2](https://github.com/cledouarec/sara/compare/sara-core-v0.9.1...sara-core-v0.9.2) - 2026-06-26

### Other

- update Cargo.toml dependencies

## [0.9.0](https://github.com/cledouarec/sara/compare/sara-core-v0.8.1...sara-core-v0.9.0) - 2026-06-12

### Added

- [**breaking**] drive edit, prompts and validation from the active schema (by @cledouarec) - #105
- [**breaking**] a custom schema replaces the built-in model entirely (by @cledouarec) - #105
- build init subcommands from the active schema (by @cledouarec) - #105
- make relations schema-defined at runtime (by @cledouarec) - #105
- make item types schema-defined at runtime (by @cledouarec) - #105
- drive markdown generation from the active schema (by @cledouarec) - #105
- store item attributes in a typed field map (by @cledouarec) - #105
- delegate ItemType/RelationshipRules to active schema (by @cledouarec) - #105
- add YAML-loadable model definition (by @cledouarec) - #105

### Changed

- move graph loading into the core service layer (by @cledouarec) - #105
- borrow paths as &Path in function signatures (by @cledouarec) - #105
- [**breaking**] drop dead code and share the frontmatter delimiter scan (by @cledouarec) - #105
- type the frontmatter entry kinds as an enum (by @cledouarec) - #105
- store peer links as relationships (by @cledouarec) - #105

### Fixed

- label query relationships by their schema relation (by @cledouarec) - #105
- [**breaking**] scan only configured repository paths at git refs (by @cledouarec) - #105
- [**breaking**] resolve revision expressions like HEAD~1 as git refs (by @cledouarec) - #105
- [**breaking**] surface skipped files and schema-load failures (by @cledouarec) - #105
- let a partial schema reference built-in types and relations (by @cledouarec) - #105

### Other

- [**breaking**] avoid redundant clones in graph diff and edit merge (by @cledouarec) - #105
- drop linear scans from diff and matrix (by @cledouarec) - #105

### Testing

- unit-cover edit service and the parse-generate round trip (by @cledouarec) - #105

### Contributors

* @cledouarec

## [0.8.1](https://github.com/cledouarec/sara/compare/sara-core-v0.8.0...sara-core-v0.8.1) - 2026-05-31

### Other

- update Cargo.toml dependencies

## [0.8.0](https://github.com/cledouarec/sara/compare/sara-core-v0.7.6...sara-core-v0.8.0) - 2026-05-07

### Changed

- migrate to gix crate (by @cledouarec) - #92

### Contributors

* @cledouarec

## [0.7.6](https://github.com/cledouarec/sara/compare/sara-core-v0.7.5...sara-core-v0.7.6) - 2026-04-17

### Fixed

- fix clippy warnings (by @cledouarec) - #77

### Contributors

* @cledouarec

## [0.7.5](https://github.com/cledouarec/sara/compare/sara-core-v0.7.4...sara-core-v0.7.5) - 2026-04-15

### Other

- update Cargo.toml dependencies

## [0.7.4](https://github.com/cledouarec/sara/compare/sara-core-v0.7.3...sara-core-v0.7.4) - 2026-04-09

### Fixed

- prevent duplicate YAML frontmatter delimiters on edit (by @cledouarec) - #73

### Contributors

* @cledouarec

## [0.7.3](https://github.com/cledouarec/sara/compare/sara-core-v0.7.2...sara-core-v0.7.3) - 2026-04-04

### Build

- remove useless dependencies (by @cledouarec) - #71

### Contributors

* @cledouarec

## [0.7.2](https://github.com/cledouarec/sara/compare/sara-core-v0.7.1...sara-core-v0.7.2) - 2026-04-02

### Styling

- reorder imports (by @cledouarec) - #67

### Contributors

* @cledouarec

## [0.7.1](https://github.com/cledouarec/sara/compare/sara-core-v0.7.0...sara-core-v0.7.1) - 2026-03-26

### Other

- update Cargo.toml dependencies

## [0.7.0](https://github.com/cledouarec/sara/compare/sara-core-v0.6.0...sara-core-v0.7.0) - 2026-03-25

### Changed

- avoid cloning items in KnowledgeGraphBuilder::build (by @cledouarec) - #61
- inline ItemType field-check methods using matches! (by @cledouarec) - #61
- use From<git2::Error> conversion instead of manual map_err in git.rs (by @cledouarec) - #61
- extract helper for repetitive relationship building in yaml parser (by @cledouarec) - #61
- remove dead code from sara-core crate (by @cledouarec) - #61
- move query module into graph as KnowledgeGraph methods (by @cledouarec) - #61
- remove dead code from parser module (by @cledouarec) - #61
- remove dead code from graph module (by @cledouarec) - #61

### Fixed

- add missing assert! in git ref parsing tests (by @cledouarec) - #61

### Contributors

* @cledouarec

## [0.6.0](https://github.com/cledouarec/sara/compare/sara-core-v0.5.4...sara-core-v0.6.0) - 2026-03-24

### Changed

- introduce TemplateRegistry with frontmatter partials (by @cledouarec) - #59
- extract ids_to_relationships helper and clean up service module (by @cledouarec) - #57
- consolidate diff, edit, init modules into service module (by @cledouarec) - #57
- extract adr and builder submodules from model/item (by @cledouarec) - #57
- extract parser/yaml submodule from markdown parser (by @cledouarec) - #57
- replace template module with generator module (by @cledouarec) - #57
- replace upstream/downstream with relationships Vec on Item (by @cledouarec) - #57
- consolidate error types into a single SaraError enum (by @cledouarec) - #57

### Fixed

- resolve clippy warnings and wire up supersedes relationships (by @cledouarec) - #57

### Contributors

* @cledouarec

## [0.5.4](https://github.com/cledouarec/sara/compare/sara-core-v0.5.3...sara-core-v0.5.4) - 2026-03-24

### Other

- update Cargo.toml dependencies

## [0.5.3](https://github.com/cledouarec/sara/compare/sara-core-v0.5.2...sara-core-v0.5.3) - 2026-02-26

### Other

- update Cargo.toml dependencies

## [0.5.2](https://github.com/cledouarec/sara/compare/sara-core-v0.5.1...sara-core-v0.5.2) - 2026-02-18

### Other

- update Cargo.toml dependencies

## [0.5.1](https://github.com/cledouarec/sara/compare/sara-core-v0.5.0...sara-core-v0.5.1) - 2026-02-05

### Other

- update Cargo.toml dependencies

## [0.5.0](https://github.com/cledouarec/sara/compare/sara-core-v0.4.0...sara-core-v0.5.0) - 2026-02-03

### Added

- *(test)* add test_utils module with shared test fixtures (by @cledouarec)
- add ADR (Architecture Decision Record) management (by @cledouarec) - #39

### Changed

- simplify config module by inlining functions (by @cledouarec) - #44
- remove location fields from ValidationError variants (by @cledouarec) - #44
- use KnowledgeGraphBuilder and remove unused functions (by @cledouarec) - #44
- [**breaking**] consolidate parse and validate commands into check (by @cledouarec) - #44
- update validation rules to use ValidationRule trait (by @cledouarec) - #44
- extract find_similar_ids_scored helper (by @cledouarec) - #44
- consolidate test helpers into test_utils module (by @cledouarec) - #44
- consolidate test helpers and reduce code duplication (by @cledouarec) - #39
- *(graph)* update to use iterator-based returns (by @cledouarec)
- *(error)* add ValidationErrorCode enum for type-safe error codes (by @cledouarec)
- *(model)* add #[must_use] and const fn annotations (by @cledouarec)
- *(cli)* restructure init command to use subcommands (by @cledouarec)
- *(templates)* update templates and remove frontmatter.tera (by @cledouarec)

### Documentation

- update sara-core readme (by @cledouarec) - #37

### Fixed

- *(template)* remove deciders body assertion from ADR test (by @cledouarec)

### Contributors

* @cledouarec

## [0.4.0](https://github.com/cledouarec/sara/compare/sara-core-v0.3.3...sara-core-v0.4.0) - 2026-01-24

### Added

- add depends_on peer dependency support for requirements (by @cledouarec) - #32

### Contributors

* @cledouarec

## [0.3.3](https://github.com/cledouarec/sara/compare/sara-core-v0.3.2...sara-core-v0.3.3) - 2026-01-21

### Other

- update Cargo.toml dependencies

## [0.3.2](https://github.com/cledouarec/sara/compare/sara-core-v0.3.1...sara-core-v0.3.2) - 2026-01-20

### Documentation

- clean changelogs (by @cledouarec) - #23

### Contributors

* @cledouarec

## [0.3.1](https://github.com/cledouarec/sara/compare/sara-core-v0.3.0...sara-core-v0.3.1) - 2026-01-20

### Added

- implement git reference comparison (by @cledouarec) - #20

### Contributors

* @cledouarec

## [0.3.0](https://github.com/cledouarec/sara/compare/sara-core-v0.2.0...sara-core-v0.3.0) - 2026-01-20

### Changed
- move Args and format enums to command modules

## [0.2.0](https://github.com/cledouarec/sara/compare/sara-core-v0.1.3...sara-core-v0.2.0) - 2026-01-20

### Changed
- remove unused line tracking from SourceLocation
- consolidate field names into FieldName enum

## [0.1.2](https://github.com/cledouarec/sara/compare/sara-core-v0.1.1...sara-core-v0.1.2) - 2026-01-16

### Other

- add readme for all crates

## [0.1.1](https://github.com/cledouarec/sara/compare/sara-core-v0.1.0...sara-core-v0.1.1) - 2026-01-16

### Added

- implement SARA requirements knowledge graph CLI