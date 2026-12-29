<p align="center">
  <img src="assets/logo.svg" alt="SARA Logo" width="150" height="150">
</p>

<h1 align="center">SARA</h1>

<p align="center">
  <a href="https://github.com/cledouarec/sara/actions/workflows/ci.yml"><img src="https://github.com/cledouarec/sara/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/cledouarec/sara/actions/workflows/codeql.yml"><img src="https://github.com/cledouarec/sara/actions/workflows/codeql.yml/badge.svg" alt="CodeQL"></a>
  <a href="https://opensource.org/license/apache-2-0"><img src="https://img.shields.io/badge/license-Apache%202.0-blue.svg" alt="License: Apache 2.0"></a>
</p>

**SARA** stands for **S**olution **A**rchitecture **R**equirement for **A**lignment.

SARA is a command-line tool that manages Architecture documents and Requirements as an interconnected knowledge graph, providing a **single source of truth** for all teams and contributors in your organization.

<p align="center">
  <img src="assets/generated/demo.gif" alt="SARA Demo" width="800">
</p>

## Table of Contents

<details>
<summary>Expand contents</summary>

- [Table of Contents](#table-of-contents)
- [Why SARA?](#why-sara)
  - [Alignment Across Teams](#alignment-across-teams)
  - [Markdown-First: A Radical Choice](#markdown-first-a-radical-choice)
- [Features](#features)
- [Installation](#installation)
  - [From crates.io (Recommended)](#from-cratesio-recommended)
  - [Using Nix](#using-nix)
  - [From Source](#from-source)
- [Quick Start](#quick-start)
- [Commands](#commands)
  - [Output Formats](#output-formats)
- [Configuration](#configuration)
  - [Environment Variables](#environment-variables)
- [Document Types](#document-types)
- [Traceability Hierarchy](#traceability-hierarchy)
- [Relationships: The Heart of SARA](#relationships-the-heart-of-sara)
  - [Relationship Types](#relationship-types)
  - [Defining Relationships in YAML](#defining-relationships-in-yaml)
  - [Peer Dependencies](#peer-dependencies)
  - [Architecture Decision Records](#architecture-decision-records)
  - [Bidirectional Traceability](#bidirectional-traceability)
  - [Relationship Fields by Item Type](#relationship-fields-by-item-type)
  - [Querying Relationships](#querying-relationships)
  - [Validation Rules](#validation-rules)
- [Custom Model Schema](#custom-model-schema)
  - [Declaring Item Types](#declaring-item-types)
    - [Identifier Formats](#identifier-formats)
  - [Field Types](#field-types)
  - [Declaring Relations](#declaring-relations)
  - [Custom Document Templates](#custom-document-templates)
- [AI Agents (MCP)](#ai-agents-mcp)
  - [Configuring an Agent](#configuring-an-agent)
  - [Tools](#tools)
- [Contributing](#contributing)
- [Security](#security)
- [License](#license)

</details>

## Why SARA?

### Alignment Across Teams

In complex organizations, requirements and architecture documents are often scattered across teams, tools, and repositories. SARA brings everyone together by creating a unified knowledge graph that ensures:

- **Traceability**: Every requirement traces back to business needs and forward to implementation
- **Consistency**: All teams work from the same source of truth
- **Visibility**: Stakeholders can see the complete picture, from solution vision to detailed design

### Markdown-First: A Radical Choice

SARA deliberately uses **plain Markdown files** with YAML frontmatter instead of proprietary formats. This is a conscious decision:

- **No vendor lock-in**: Your requirements live in plain text files you own forever
- **Universal readability**: Anyone can read and edit documents without special software
- **Developer-friendly**: Markdown is the lingua franca of technical documentation
- **Git-native**: Full version control, branching, merging, and code review workflows
- **AI-ready**: Plain text formats are ideal for AI agents and LLMs - your requirements can be easily parsed, analyzed, and used as context for automated workflows and intelligent assistants
- **Future-proof**: Switch tools anytime - your data remains accessible
- **Zero dependencies**: No databases, no servers, no subscriptions
- **DRY principle**: Reuse your existing documentation - architecture diagrams, solution presentations, and product pages become part of your knowledge graph without duplication

Your requirements are too important to be trapped in a proprietary system. And your documentation should work harder - write once, trace everywhere.

## Features

- **Multi-Repository Support** - Aggregate documents from multiple Git repositories into a unified graph
- **Validation** - Detect broken references, orphaned items, circular dependencies, and duplicate identifiers
- **Traceability Queries** - Traverse upstream (toward Solution) or downstream (toward Detailed Designs)
- **Coverage Reports** - Generate traceability matrices and coverage reports in multiple formats
- **Version Comparison** - Compare knowledge graphs between Git commits or branches
- **Document Initialization** - Generate YAML frontmatter templates for new documents
- **Custom Model Schema** - Define your own document types, fields and relations in YAML, without recompiling
- **AI Agents (MCP)** - Serve the knowledge graph to AI coding agents through the Model Context Protocol

## Installation

### From crates.io (Recommended)

```bash
cargo install sara-cli
```

### Using Nix

With [Nix](https://nixos.org/) and flakes enabled, run SARA without installing
it:

```bash
nix run github:cledouarec/sara -- --version
```

Or install it into your profile:

```bash
nix profile install github:cledouarec/sara
```

To use SARA from another flake, add it as an input:

```nix
{
  inputs.sara.url = "github:cledouarec/sara";
}
```

The package is exposed as `packages.<system>.default` for `x86_64-linux`,
`aarch64-linux` and `aarch64-darwin`.

SARA is also packaged in [nixpkgs](https://github.com/NixOS/nixpkgs) as `sara`,
currently in the unstable channels only. It may lag behind the latest release;
use the flake above to get the newest version.

Run it, or install it into your profile, from nixpkgs:

```bash
nix run github:NixOS/nixpkgs/nixos-unstable#sara -- --version
nix profile install github:NixOS/nixpkgs/nixos-unstable#sara
```

If your configuration already follows an unstable channel, add the package to
NixOS or nix-darwin:

```nix
{ pkgs, ... }:
{
  environment.systemPackages = [ pkgs.sara ];
}
```

Or to Home Manager:

```nix
{ pkgs, ... }:
{
  home.packages = [ pkgs.sara ];
}
```

### From Source

```bash
# Clone the repository
git clone https://github.com/cledouarec/sara.git
cd sara

# Build and install
cargo install --path sara-cli

# Verify installation
sara --version
```

## Quick Start

<p align="center">
  <img src="assets/generated/demo-new.gif" alt="SARA Demo" width="800">
</p>

## Commands

| Command | Description |
|---------|-------------|
| `sara check` | Parse documents and validate graph integrity |
| `sara diff <REF1> <REF2>` | Compare graphs between Git references |
| `sara edit <ID>` | Edit existing document metadata by item ID |
| `sara init` | Create a starter configuration file (`sara.toml`) |
| `sara mcp` | Serve the knowledge graph to AI agents over the Model Context Protocol |
| `sara new <FILE>` | Create a traceability item in a Markdown file |
| `sara query <ID>` | Query items and traceability chains |
| `sara report coverage` | Generate coverage report |
| `sara report matrix` | Generate traceability matrix |
| `sara schema` | Export the active model schema as YAML |

### Output Formats

Most commands support multiple output formats:

```bash
# Text output (default)
sara report coverage

# JSON output
sara report coverage --format json

# CSV output
sara report matrix --format csv -o matrix.csv
```

## Configuration

Sara uses a TOML configuration file (`sara.toml` by default). `sara init` creates one with every setting at its default value; `--force` replaces an existing file.

A complete example:

```toml
# Optional: YAML file defining a custom domain model
model_schema = "model.yaml"

[repositories]
paths = [
    "./docs",
    "../other-repo/specs"
]

[validation]
strict_mode = false  # Enable strict validation (non-critical issues become errors)

[output]
colors = true
emojis = true

[templates]
paths = ["./templates"]  # Custom template directories (.tera document overrides)
```

### Environment Variables

| Variable | Description |
|----------|-------------|
| `SARA_CONFIG` | Path to configuration file |
| `NO_COLOR` | Disable colored output when set |

## Document Types

Out of the box, Sara recognizes 10 document types forming a requirements hierarchy. They are the built-in default of a fully data-driven model: you can extend or redefine them with a [custom model schema](#custom-model-schema).

| Type | YAML Value | Description |
|------|------------|-------------|
| Solution | `solution` | Customer-facing solution |
| Use Case | `use_case` | Customer/market need |
| Scenario | `scenario` | Abstract system behavior |
| System Requirement | `system_requirement` | Quantifiable system-level need |
| System Architecture | `system_architecture` | Platform implementation |
| Hardware Requirement | `hardware_requirement` | Hardware-specific need |
| Software Requirement | `software_requirement` | Software-specific need |
| HW Detailed Design | `hardware_detailed_design` | Hardware implementation |
| SW Detailed Design | `software_detailed_design` | Software implementation |
| Architecture Decision Record | `architecture_decision_record` | Cross-cutting design decision |

## Traceability Hierarchy

```mermaid
erDiagram
    Solution {
        string id PK
        string name
        string description
    }

    UseCase {
        string id PK
        string name
        string description
        string[] refines FK
    }

    Scenario {
        string id PK
        string name
        string description
        string[] refines FK
    }

    SystemRequirement {
        string id PK
        string name
        string description
        string specification
        string[] derives_from FK
        string[] depends_on FK
    }

    SystemArchitecture {
        string id PK
        string name
        string description
        string platform
        string[] satisfies FK
    }

    HardwareRequirement {
        string id PK
        string name
        string description
        string specification
        string[] derives_from FK
        string[] depends_on FK
    }

    SoftwareRequirement {
        string id PK
        string name
        string description
        string specification
        string[] derives_from FK
        string[] depends_on FK
    }

    HardwareDetailedDesign {
        string id PK
        string name
        string description
        string[] satisfies FK
    }

    SoftwareDetailedDesign {
        string id PK
        string name
        string description
        string[] satisfies FK
    }

    ArchitectureDecisionRecord {
        string id PK
        string name
        string description
        string status
        string[] deciders
        string[] justifies FK
        string[] supersedes FK
    }

    Solution ||--o{ UseCase : "is_refined_by"
    UseCase ||--o{ Scenario : "is_refined_by"
    Scenario ||--o{ SystemRequirement : "derives"
    SystemRequirement ||--o{ SystemArchitecture : "is_satisfied_by"
    SystemArchitecture ||--o{ HardwareRequirement : "derives"
    SystemArchitecture ||--o{ SoftwareRequirement : "derives"
    HardwareRequirement ||--o{ HardwareDetailedDesign : "is_satisfied_by"
    SoftwareRequirement ||--o{ SoftwareDetailedDesign : "is_satisfied_by"
    SystemRequirement }o--o{ SystemRequirement : "depends_on"
    HardwareRequirement }o--o{ HardwareRequirement : "depends_on"
    SoftwareRequirement }o--o{ SoftwareRequirement : "depends_on"
    ArchitectureDecisionRecord ||--o{ SystemArchitecture : "justifies"
    ArchitectureDecisionRecord ||--o{ SoftwareDetailedDesign : "justifies"
    ArchitectureDecisionRecord ||--o{ HardwareDetailedDesign : "justifies"
    ArchitectureDecisionRecord }o--o{ ArchitectureDecisionRecord : "supersedes"
```

## Relationships: The Heart of SARA

Relationships are what transform isolated documents into a connected knowledge graph. They establish traceability between items, enabling impact analysis, coverage tracking, and requirement validation.

### Relationship Types

SARA uses semantic relationship names that reflect the nature of the connection:

| Relationship | Direction | Usage |
|--------------|-----------|-------|
| `refines` / `is_refined_by` | Upstream / Downstream | Solution ↔ Use Case ↔ Scenario |
| `derives_from` / `derives` | Upstream / Downstream | Scenario ↔ System Requirement, System Architecture ↔ HW/SW Requirement |
| `satisfies` / `is_satisfied_by` | Upstream / Downstream | System Requirement ↔ System Architecture, HW/SW Requirement ↔ Detailed Design |
| `depends_on` / `is_required_by` | Peer (same type) | Requirement ↔ Requirement (same level dependencies) |
| `justifies` / `justified_by` | Upstream / Downstream | ADR ↔ System Architecture, Detailed Design |
| `supersedes` / `superseded_by` | Peer (same type) | ADR ↔ ADR |

### Defining Relationships in YAML

Relationships are defined in the YAML frontmatter using reference fields:

```yaml
---
id: "SYSREQ-001"
type: system_requirement
name: "Authentication Response Time"
# Upstream: where this requirement comes from
derives_from:
  - "SCEN-001"
  - "SCEN-002"
# Downstream: what implements this requirement
is_satisfied_by:
  - "SYSARCH-001"
# Peer: dependencies on other requirements of the same type
depends_on:
  - "SYSREQ-002"  # Must have session management before auth timing
---
```

### Peer Dependencies

Requirements can depend on other requirements of the same type using `depends_on` / `is_required_by`. This is useful for:

- **Prerequisite requirements**: the authentication requirement depends on the session one
- **Ordering constraints**: the power requirement must be satisfied before the CPU one
- **Shared foundations**: multiple SW requirements depend on the logging one

```yaml
---
id: "SWREQ-003"
type: software_requirement
name: "Retry Logic with Exponential Backoff"
derives_from:
  - "SYSARCH-001"
depends_on:
  - "SWREQ-001"  # Logging: retry events must be logged
  - "SWREQ-002"  # Configuration: retry params come from config
---
```

### Architecture Decision Records

ADRs capture significant design decisions and link them to the artifacts they justify. They have a lifecycle status and track decision-makers:

```yaml
---
id: "ADR-001"
type: architecture_decision_record
name: "Use JWT for Authentication"
status: accepted
deciders:
  - "Alice Smith"
  - "Bob Johnson"
# Design artifacts this decision justifies
justifies:
  - "SYSARCH-001"  # Authentication architecture
  - "SWDD-001"     # Auth service implementation
---

# Context

We need a stateless authentication mechanism for our microservices.

# Decision

Use JWT (JSON Web Tokens) for authentication between services.

# Consequences

- Stateless: no session storage needed
- Tokens can be validated without database lookup
- Must handle token expiration and refresh
```

When a decision is replaced, use `supersedes` to maintain the decision history:

```yaml
---
id: "ADR-002"
type: architecture_decision_record
name: "Switch to OAuth 2.0 with JWT"
status: accepted
deciders:
  - "Alice Smith"
supersedes:
  - "ADR-001"  # This ADR replaces the previous auth decision
justifies:
  - "SYSARCH-001"
  - "SWDD-001"
---
```

### Bidirectional Traceability

You only need to define the relationship in one direction - SARA automatically infers the reverse link:

```yaml
# In SCEN-001.md - defines downstream link
---
id: "SCEN-001"
derives:
  - "SYSREQ-001"
---

# OR in SYSREQ-001.md - defines upstream link (equivalent)
---
id: "SYSREQ-001"
derives_from:
  - "SCEN-001"
---
```

Both approaches create the same bidirectional relationship in the graph.

> [!TIP]
> **Best Practice: Bottom-Up Linking**
>
> While both directions are supported, we recommend using **upstream links** (bottom-up strategy). Lower-level items should reference the higher-level items they derive from or satisfy:
>
> - A Software Detailed Design knows which Software Requirements it `satisfies`
> - A System Requirement knows which Scenarios it `derives_from`
> - A Use Case knows which Solution it `refines`
>
> This approach reflects natural knowledge flow: implementation details know their purpose, but high-level solutions shouldn't need to know every design decision. A Solution document shouldn't list all Use Cases - that would require constant updates as the system evolves.
>
> Both directions remain supported for flexibility in particular cases, but upstream linking should be your default choice.

### Relationship Fields by Item Type

| Item Type | Upstream Field | Downstream Field | Peer Dependencies |
|-----------|----------------|------------------|-------------------|
| Solution | - | `is_refined_by` | - |
| Use Case | `refines` | `is_refined_by` | - |
| Scenario | `refines` | `derives` | - |
| System Requirement | `derives_from` | `is_satisfied_by` | `depends_on` / `is_required_by` |
| System Architecture | `satisfies` | `derives`, `justified_by` | - |
| HW/SW Requirement | `derives_from` | `is_satisfied_by` | `depends_on` / `is_required_by` |
| HW/SW Detailed Design | `satisfies` | `justified_by` | - |
| Architecture Decision Record | `justifies` | - | `supersedes` / `superseded_by` |

### Querying Relationships

Once relationships are defined, you can traverse the graph:

```bash
# Find everything that traces up to business needs
sara query SWDD-001 --upstream

# Output:
# SWDD-001: Auth Service Implementation
# └── SWREQ-001: JWT Token Generation
#     └── SYSARCH-001: Authentication Architecture
#         └── SYSREQ-001: Response Time Requirement
#             └── SCEN-001: User Login Scenario
#                 └── UC-001: User Authentication
#                     └── SOL-001: Customer Portal

# Find everything that implements a scenario
sara query SCEN-001 --downstream

# Limit how far a traversal goes, or keep only some item types
sara query SOL-001 --downstream --depth 2
sara query SOL-001 --downstream --type software_requirement

# Without a direction, --type filters the direct relationships
sara query UC-001 --type solution

# Render a traversal as a raw Mermaid flowchart (no code fence)
sara query UC-001 --upstream --format mermaid

# Output:
# flowchart BT
#     SOL-001["SOL-001<br>Customer Portal"]
#     UC-001["UC-001<br>User Authentication"]
#     UC-001 -->|refines| SOL-001
#     class UC-001 origin
#     class SOL-001 solution
#     class UC-001 use_case
```

The Mermaid diagram draws every relationship between the items the traversal
returned, so an item linked to several parents keeps all of its edges. The
layout is bottom-to-top: arrows point from the items that refine, derive from
or satisfy others up to the items they trace to, so solutions sit at the top
and implementation items at the bottom.
`--depth` and `--type` apply as usual. Without `--upstream` or `--downstream`,
the diagram shows the item and its direct relationships, `--type` keeping
only the related items of the given types.

The queried item is assigned the `origin` class, and every node a class named
after its item type id, as defined in the schema (`solution`,
`hardware_requirement`, a custom type of your own model…). These classes carry
no style by default: append your own `classDef` statements to the diagram to
emphasize the origin or color each type, using any of the attributes documented
in the [Mermaid flowchart styling reference](https://mermaid.js.org/syntax/flowchart.html#styling-and-classes).

Source of the diagram below, as printed by `sara query SYSARCH-001 --format mermaid`
with three `classDef` lines appended:

```text
flowchart BT
    ADR-001["ADR-001<br>Hub-Based Hybrid Architecture"]
    HWREQ-001["HWREQ-001<br>Zigbee Radio Module"]
    HWREQ-002["HWREQ-002<br>Central Hub Hardware"]
    SWREQ-001["SWREQ-001<br>MQTT Client Library"]
    SWREQ-002["SWREQ-002<br>Push Notification SDK Integration"]
    SYSARCH-001["SYSARCH-001<br>Communication Architecture"]
    SYSREQ-001["SYSREQ-001<br>Device Command Latency"]
    SYSREQ-002["SYSREQ-002<br>Security Alert Delivery"]
    ADR-001 -->|justifies| SYSARCH-001
    HWREQ-001 -->|derives_from| SYSARCH-001
    HWREQ-002 -->|derives_from| SYSARCH-001
    SWREQ-001 -->|derives_from| SYSARCH-001
    SWREQ-002 -->|derives_from| SYSARCH-001
    SYSARCH-001 -->|satisfies| SYSREQ-001
    SYSARCH-001 -->|satisfies| SYSREQ-002
    SYSREQ-002 -->|depends_on| SYSREQ-001
    class SYSARCH-001 origin
    class ADR-001 architecture_decision_record
    class HWREQ-001,HWREQ-002 hardware_requirement
    class SWREQ-001,SWREQ-002 software_requirement
    class SYSARCH-001 system_architecture
    class SYSREQ-001,SYSREQ-002 system_requirement

    %% ---- user customization, appended after the generated diagram ----
    classDef origin stroke-width:3px
    classDef hardware_requirement fill:lightblue,stroke:blue,color:black
    classDef software_requirement fill:lightgreen,stroke:green,color:black
```

Rendered:

```mermaid
flowchart BT
    ADR-001["ADR-001<br>Hub-Based Hybrid Architecture"]
    HWREQ-001["HWREQ-001<br>Zigbee Radio Module"]
    HWREQ-002["HWREQ-002<br>Central Hub Hardware"]
    SWREQ-001["SWREQ-001<br>MQTT Client Library"]
    SWREQ-002["SWREQ-002<br>Push Notification SDK Integration"]
    SYSARCH-001["SYSARCH-001<br>Communication Architecture"]
    SYSREQ-001["SYSREQ-001<br>Device Command Latency"]
    SYSREQ-002["SYSREQ-002<br>Security Alert Delivery"]
    ADR-001 -->|justifies| SYSARCH-001
    HWREQ-001 -->|derives_from| SYSARCH-001
    HWREQ-002 -->|derives_from| SYSARCH-001
    SWREQ-001 -->|derives_from| SYSARCH-001
    SWREQ-002 -->|derives_from| SYSARCH-001
    SYSARCH-001 -->|satisfies| SYSREQ-001
    SYSARCH-001 -->|satisfies| SYSREQ-002
    SYSREQ-002 -->|depends_on| SYSREQ-001
    class SYSARCH-001 origin
    class ADR-001 architecture_decision_record
    class HWREQ-001,HWREQ-002 hardware_requirement
    class SWREQ-001,SWREQ-002 software_requirement
    class SYSARCH-001 system_architecture
    class SYSREQ-001,SYSREQ-002 system_requirement

    %% ---- user customization, appended after the generated diagram ----
    classDef origin stroke-width:3px
    classDef hardware_requirement fill:lightblue,stroke:blue,color:black
    classDef software_requirement fill:lightgreen,stroke:green,color:black
```

### Validation Rules

SARA validates your relationships to ensure graph integrity:

- **Broken references**: Links to non-existent items
- **Circular dependencies**: A → B → C → A (cycles indicate modeling errors)
- **Orphan items**: Items with no upstream parent (configurable as warning or error)
- **Invalid relationships**: Wrong relationship type for item types (e.g., a Solution cannot `derive_from`)
- **Duplicate identifiers**: Same ID used in multiple files

```bash
# Parse and validate all relationships
sara check

# Strict mode: treat orphan items and other non-critical issues as errors
sara check --strict

# Output as JSON
sara check --format json

# Write output to file
sara check -o results.json --format json
```

## Custom Model Schema

The 10 built-in document types are only the default model. The whole domain model - item types, their typed fields, the relation catalog and the allowed links - can be defined in a YAML file loaded at runtime, with no recompilation.

A custom schema **replaces the built-in model entirely**: only the types and relations it declares exist, and every reference inside the file must resolve within the file. The natural workflow is therefore to start from the built-in model and edit it:

```bash
# Export the active model (the built-in one when none is configured)
sara schema -o model.yaml

# Always available, even when a custom schema is configured
sara schema --builtin
```

Then point your configuration at the schema file:

```toml
model_schema = "model.yaml"
```

### Declaring Item Types

Add your types to the exported model (or trim it down to your own):

```yaml
item_types:
- id: stakeholder_requirement
  display_name: Stakeholder Requirement
  prefix: STKREQ
  id_format: "{prefix}-{seq:03}"
  parent_types:
  - solution
  fields:
  - name: rationale
    display_name: Rationale
    field_type: text
    required: true
    placeholder: Explain why the stakeholder needs this.
  - name: review_date
    display_name: Review date
    field_type: date
  allowed_targets:
  - relation: refines
    targets:
    - solution
```

| Key | Required | Description |
|-----|----------|-------------|
| `id` | yes | Snake_case identifier, used as the `type:` value in frontmatter |
| `display_name` | yes | Human-readable label used in reports and help texts |
| `prefix` | yes | Identifier prefix (e.g. `STKREQ-001`); its lowercase form becomes the `sara new` alias |
| `id_format` | yes | Identifier template driving generation, suggestion and `sara check` (see below) |
| `parent_types` | no | Types a parent must have; empty for hierarchy roots |
| `fields` | no | Typed frontmatter fields (see below) |
| `allowed_targets` | no | Relations this type may declare, with their valid target types |

#### Identifier Formats

`id_format` uses Sara's own placeholder syntax, not [Tera](https://keats.github.io/tera/docs/): literal text plus `{placeholder}` segments (`{{` and `}}` escape literal braces). The same template generates new identifiers (`sara new`), recognizes existing ones when suggesting the next sequence number, and backs a `sara check` warning when an item's id does not match its type's format.

| Placeholder | Renders | Notes |
|-------------|---------|-------|
| `{prefix}` | The type's `prefix` key | |
| `{id}` | The type's `id` key | |
| `{seq}` / `{seq:0N}` | Per-type counter, zero-padded to N digits | At most one; recognition accepts any width, so unpadded legacy ids still count |
| `{year}` `{month}` `{day}` | UTC date at creation (4/2/2 digits) | Frozen in the id, never recomputed |
| `{date}` | Shorthand for `{year}{month}{day}` | |
| `{uuid4}` / `{uuid7}` | A random / time-ordered UUID | At most one each; unique without coordination across git branches |

A format must contain at least one uniqueness source (`{seq}`, `{uuid4}` or `{uuid7}`), and `{seq}` must be followed by the end of the format or a literal that does not start with a digit — violations are rejected when the schema loads.

The sequence counter is scoped to the rendered pattern: when `sara new` suggests the next id under `id_format: "{prefix}-{year}-{seq:02}"`, the first stakeholder requirement of 2027 is suggested as `STKREQ-2027-01` even if `STKREQ-2026-14` exists. Both the interactive and the non-interactive form scan the configured repositories to continue the sequence, so two consecutive `sara new` inside them never hand out the same id; pass `--id` to choose one explicitly. An id already carried by another item is refused rather than duplicated, whether it comes from the suggestion or from `--id`. With `id_format: "{prefix}-{uuid4}"`, `sara new` mints ids like `STKREQ-8f14e45f-ceea-467f-a8d9-91f6a2c9be03` with no sequence scan at all.

Each field declares `name`, `display_name`, a `field_type`, an optional `required` flag and an optional `placeholder` used when `sara new` runs without input for a required field.

A custom type behaves exactly like a built-in one across the whole pipeline:

```bash
# A generated subcommand with flags derived from the declared fields...
sara new stakeholder-requirement docs/STKREQ-001.md \
  --name "Operator overview" \
  --rationale "Operators need a single pane of glass."

# ...including the prefix alias, validation, queries and reports
sara new stkreq docs/STKREQ-002.md
sara query STKREQ-001 --upstream
sara query SOL-001 --type stakeholder_requirement --downstream
```

### Field Types

| `field_type` | Frontmatter value |
|--------------|-------------------|
| `text` | Free-form string |
| `!enum` with `values` | One value among a closed set (validated at parse time) |
| `item_ref` | Reference to another item's identifier |
| `!list <inner>` | Ordered list of an inner type (e.g. `!list text`, `!list item_ref`) |
| `date` | ISO-8601 date |

```yaml
fields:
- name: status
  display_name: Status
  field_type: !enum
    values:
    - draft
    - approved
  required: true
  placeholder: draft
- name: reviewers
  display_name: Reviewers
  field_type: !list text
```

### Declaring Relations

Relations come in pairs with symmetric inverses and a direction. The validity matrix is **derived** from the `allowed_targets` each type declares - there is no separate matrix to maintain.

```yaml
# Added to a schema that also declares system_requirement and its relations
item_types:
- id: test_case
  display_name: Test Case
  prefix: TC
  id_format: "{prefix}-{seq:03}"
  parent_types:
  - system_requirement
  fields: []
  allowed_targets:
  - relation: verifies
    targets:
    - system_requirement
relations:
- id: verifies
  display_name: Verifies
  inverse: is_verified_by
  direction: upstream
  primary: true
- id: is_verified_by
  display_name: Is verified by
  inverse: verifies
  direction: downstream
  primary: false
```

| Key | Description |
|-----|-------------|
| `id` | Snake_case identifier, used as the frontmatter field name |
| `display_name` | Human-readable label |
| `inverse` | Id of the inverse relation (`relation(inverse).inverse` must point back) |
| `direction` | `upstream` (toward the root), `downstream`, or `peer` (between items of the same type) |
| `primary` | `true` for the declared side of the pair; inverse edges are derived for traversal |

A document of the type above can then use the relation like any built-in one:

```yaml
---
id: "TC-001"
type: test_case
name: "Latency check"
verifies:
  - "SYSREQ-001"
---
```

Peer relations (like the built-in `depends_on` and `supersedes`) are optional links between items of the same type; cycles across them are reported by `sara check` like any other circular dependency.

### Custom Document Templates

`sara new` renders new documents with a built-in body per type, and a generic body listing the declared fields for types that have none. You can override the body of any type with a [Tera](https://keats.github.io/tera/) template named after the type id, discovered through the `[templates]` configuration:

```toml
[templates]
paths = ["./templates"]  # picks up ./templates/<type_id>.tera files
```

```jinja
{% include "frontmatter.tera" %}

# Stakeholder Requirement: {{ name }}

## Rationale

{{ rationale | default(value="[Why is this needed?]") }}
```

The `frontmatter.tera` partial renders the YAML header from the declared fields and relations; every declared field value is also available as a variable in the body.

## AI Agents (MCP)

`sara mcp` serves the knowledge graph to AI coding agents such as Claude Code, Codex CLI, Gemini CLI or Cursor, and to any other [Model Context Protocol](https://modelcontextprotocol.io) client. Instead of reading and cross-referencing Markdown files, the agent asks SARA for the items, links and checks it needs, which keeps its context small and accurate.

The server talks over standard input and output. Start it in the project directory, where it reads `sara.toml` like any other command: relative paths in `sara.toml` are resolved from the working directory, so `-c`/`--config` alone is not enough from elsewhere. If your client cannot set the server's working directory (often a `cwd` setting), pass absolute repository paths with `-r`/`--repository`.

### Configuring an Agent

Claude Code:

```bash
claude mcp add sara -- sara mcp
```

Codex CLI (`~/.codex/config.toml`):

```toml
[mcp_servers.sara]
command = "sara"
args = ["mcp"]
```

Gemini CLI (`.gemini/settings.json`), Cursor (`.cursor/mcp.json`) and most other clients:

```json
{
  "mcpServers": {
    "sara": { "command": "sara", "args": ["mcp"] }
  }
}
```

### Tools

| Tool | Description |
|------|-------------|
| `sara_search_items` | Find items by the words of a query in their id, name, description, fields and body, best matches first; list items when the query is empty |
| `sara_get_item` | Read one item: fields, file, direct links in both directions and Markdown body |
| `sara_trace_item` | Follow traceability links upstream, downstream or both, each item reported once |
| `sara_analyze_impact` | List the items a change may impact, through downstream links and dependencies |
| `sara_validate` | Check the whole graph, like `sara check` |
| `sara_describe_model` | Describe the item types, fields and relations of the active model |
| `sara_create_item` | Create an item in a new Markdown file, or in an existing one without frontmatter |
| `sara_update_item` | Change the name, description, fields or relations of an item, rewriting only those entries |

Read tools never modify files. Write tools check every input before writing and only write Markdown files inside the configured repositories.

The server reads the files again on every request, so it always sees the agent's own edits. The model schema is loaded once at startup: restart the server after changing `model_schema`.

The MCP server is part of the default `sara` binary. To build the CLI without it, run `cargo install sara-cli --no-default-features`.

## Contributing

Contributions are welcome! Please read our [Contributing Guide](CONTRIBUTING.md)
for details on how to submit pull requests, coding standards, and development
setup.

## Security

Please do not report security vulnerabilities through public issues. Read our
[Security Policy](SECURITY.md) to report them privately and to learn which
versions receive fixes.

## License

This project is licensed under the Apache 2.0 License - see the [LICENSE](LICENSE)
file for details.
