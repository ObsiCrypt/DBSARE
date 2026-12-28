> **[Copyright © 2025 ObsiCrypt (Montassar Ben Moussa Ben Mouhamed Marzouki). All rights reserved.](COPYRIGHT.md)**

# DBSARE

<div align="center">

# DBSARE

**Dynamic Behavioral Security & Adaptive Reasoning Engine**

**Evidence-Grounded AI Cyber Defense Engineer**

**Windows + Linux · Rust + Python · Model-Agnostic · Owner-Governed**

[![Owner](https://img.shields.io/badge/Owner-ObsiCrypt-111827)](https://github.com/ObsiCrypt)
[![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux-2563eb)](#platforms-and-runtime)
[![Architecture](https://img.shields.io/badge/Architecture-Rust%20%2B%20Python-7c3aed)](#rust--python-architecture)
[![Status](https://img.shields.io/badge/Status-Phase%203%20In%20Progress-0ea5e9)](docs/STATUS.md)

**English · العربية**

</div>

---

![DBSARE](docs/assets/dbsare-banner.svg)

> **DBSARE is not a chatbot, scanner, SIEM, or an LLM wrapper.** It is an evidence-grounded cyber-defense system. AI models are replaceable reasoning and inference components operating inside boundaries defined by the system and its Owner.

## Project identity

| Attribute | Identity |
|---|---|
| Project | DBSARE — DBSARE — Dynamic Behavioral Security & Adaptive Reasoning Engine |
| Owner | [ObsiCrypt](https://github.com/ObsiCrypt) |
| Author | ObsiCrypt |
| Maintainer | ObsiCrypt |
| Repository | [ObsiCrypt/DBSARE](https://github.com/ObsiCrypt/DBSARE) |
| Copyright | © 2025 ObsiCrypt (Montassar Ben Moussa Ben Mouhamed Marzouki) — [Full notice](COPYRIGHT.md) |
| License | Proprietary — [LICENSE](LICENSE) · [Legal and IP Policy](docs/LEGAL_AND_IP_POLICY.md) |
| Identity policy | [docs/PROJECT_IDENTITY.md](docs/PROJECT_IDENTITY.md) |

## Ownership and license

**DBSARE is proprietary software and documentation. All rights in original project materials are reserved by the identified rights holder, subject to third-party rights and applicable law.** This repository does not grant an open-source license or general permission to use, copy, modify, redistribute, or commercially exploit DBSARE.

The repository is public for visibility and review. GitHub's own Terms of Service permit certain viewing and forking activities within GitHub.com; that platform permission is not a general project license or permission for external redistribution or commercial exploitation.

- [Proprietary License and Usage Restrictions](LICENSE)
- [Copyright Notice](COPYRIGHT.md)
- [Legal and Intellectual Property Policy](docs/LEGAL_AND_IP_POLICY.md)

Third-party components remain governed by their own licenses. Contributions do not automatically transfer ownership; separate written terms are required before project incorporation where rights need to be granted.

## Mission

Build a personal AI Cyber Defense Engineer for authorized, controlled environments. DBSARE is intended to observe systems, collect and preserve evidence, normalize telemetry, model entities and relationships, correlate events, reason with explicit uncertainty, investigate suspicious activity, recommend bounded defensive actions, verify outcomes, retain validated knowledge, and produce auditable reports.

The system—not the language model—owns identity, state, permissions, policy, evidence provenance, and execution authority.

## System lifecycle

```text
Observe → Collect → Preserve → Normalize → Correlate
   → Model Environment → Reason → Investigate
   → Recommend → Authorize → Execute Bounded Action
   → Verify → Retain Validated Knowledge → Report
```

## Master architecture

![DBSARE Architecture](docs/assets/dbsare-architecture.svg)

```mermaid
flowchart TB
    OWNER[Owner: ObsiCrypt] --> UI[Dashboard / CLI / Voice]
    UI --> CORE[DBSARE Core and Organization Engine]
    CORE --> CEO[CEO Agent]
    CEO --> EMP[Employee Agents / Departments]
    CORE --> POLICY[Core Policy and Permission Engine]
    CORE --> PY[Python Intelligence Runtime]
    PY --> MODELS[Provider / Runtime / Model Adapters]
    PY --> BRAIN[Brain, Memory and Environment Model]
    PY --> REASON[Reasoning, Correlation and Investigation]
    TELEMETRY[Windows and Linux Native Adapters] --> CONTRACTS[Versioned Telemetry and Evidence Contracts]
    CONTRACTS --> EVIDENCE[Evidence Pipeline and Store]
    EVIDENCE --> BRAIN
    EVIDENCE --> REASON
    POLICY --> BROKER[Rust Enforcement and Execution Boundary]
    BROKER --> ACTIONS[Allowlisted, Bounded OS Actions]
    ACTIONS --> VERIFY[Verification and Audit]
    VERIFY --> EVIDENCE
```

### Core subsystems

- **Core and Organization Engine:** system lifecycle, task coordination, Owner governance, CEO Agent, departments, employee Agents, delegation, and scoped communication.
- **Telemetry and Evidence:** platform collectors, parsers, normalizers, versioned contracts, provenance, integrity, and evidence storage.
- **Brain:** the cybersecurity environment model—hosts, services, processes, domains, events, vulnerabilities, and their relationships.
- **Memory:** session context, long-term knowledge, environment history, investigation history, and validated outcomes. Brain and Memory are related but separate.
- **Reasoning and Investigation:** evidence-grounded facts, hypotheses, inferences, confidence, missing-evidence planning, validation, and reports.
- **Policy and Security:** deny-by-default authorization, least privilege, allowlisted operations, approvals, bounded execution, verification, and audit.
- **Model Integration:** provider, model, artifact, runtime, adapter, capability, assignment, and usage are separate concepts.
- **Interfaces:** Dashboard, CLI, and Voice are interaction surfaces over the same Core—not independent brains.

## Rust + Python architecture

DBSARE uses a deliberate hybrid architecture. It is not a blanket rewrite and does not move every subsystem into Rust.

| Rust | Python |
|---|---|
| Native Windows/Linux telemetry adapters where required | Core application and workflow orchestration |
| High-throughput ingestion, buffering, filtering, and backpressure | Organization, CEO and Employee Agent runtime |
| OS integration and resource supervision | Model/provider/runtime registry and adapters |
| Evidence-integrity primitives where justified | Brain, Memory, reasoning, correlation, investigation |
| Final privileged execution broker and enforcement boundary | AI/ML, analytics, reporting, dashboard backend |
| IPC/service components where isolation or performance warrants them | Research integrations and model usage analytics |

**Boundary rules**

1. Shared communication uses explicit, versioned contracts.
2. Each subsystem has one authoritative implementation owner; do not duplicate logic across languages.
3. Python may prepare requests, but cannot bypass the Rust enforcement boundary for privileged operations.
4. Rust is adopted where native integration, measured performance, resource control, or security isolation justifies it.
5. Existing Python foundations remain until replacement components pass parity, contract, security, and performance tests.
6. The Rust workspace under `rust/` includes shared foundation primitives, local IPC, bounded host/process/network collectors, read-only Windows SCM and Linux systemd service discovery, and explicit capability events. It is not the enforcement broker or complete telemetry hardening suite.

See [Rust/Python Boundaries](docs/architecture/RUST_PYTHON_BOUNDARIES.md) and [Cross-Language Contracts](docs/architecture/CROSS_LANGUAGE_CONTRACTS.md).

## Platforms and runtime

Windows and Linux are first-class targets. Platform-specific collectors translate native operating-system data into shared, versioned telemetry and evidence contracts. Unsupported, disabled, permission-denied, and unhealthy capabilities must be reported explicitly.

Initial telemetry work is read-only. Platform-specific implementation must not be represented as complete until the corresponding adapters and tests exist.

## AI organization and model strategy

### Owner and Agents

- **Owner:** ObsiCrypt; final authority over architecture, provider/model allowlists, sensitive permissions, and releases.
- **CEO Agent:** coordinates work, assigns tasks, delegates within policy, and reports to the Owner. CEO is an Agent—not the security authority or a mandatory bottleneck for every direct interaction.
- **Employee Agents:** specialist identities with defined responsibilities, tools, permissions, context scope, and lifecycle.
- Agent identity is independent of the model assigned to it. Agents may communicate directly where policy permits; delegation cannot increase authority.
- Creation of Agents and sensitive permissions requires Owner-controlled approval.

### Model operation modes

| Mode | Behavior |
|---|---|
| **Single-Model** | One available model is assigned to CEO, which handles all supported workflows. No fictional model instances. |
| **Multi-Model** | Specialized Agents can use dedicated or shared models. |
| **Hybrid** | CEO coordinates while selected specialists use suitable models; shared models are allowed within resource limits. |

Model groups and assignments support Manual, Group, Automatic, and Hybrid strategies. Automatic routing stays within Owner-approved providers, models, capabilities, privacy rules, and budgets. The CEO model does not silently change when new models are registered.

### Provider and runtime compatibility

DBSARE aims to support local and cloud models through replaceable adapters. Candidate runtimes and providers are documented as integration targets, not guaranteed compatibility. Every integration must validate its protocol, model format, dependencies, capabilities, hardware requirements, license/terms, and failure behavior.

Usage records distinguish provider-reported usage, estimated cost, invoice-confirmed cost, and unknown values. Missing cost data is never fabricated.

See [Organization Architecture](docs/organization/ORGANIZATION_ARCHITECTURE.md), [Universal Model Architecture](docs/models/UNIVERSAL_MODEL_ARCHITECTURE.md), and [Model Groups and Assignments](docs/models/MODEL_GROUPS_AND_ASSIGNMENTS.md).

## Brain, Memory, evidence, and reasoning

### Brain vs Memory

The **Brain** models what DBSARE knows about the monitored environment and the relationships between entities. **Memory** stores information retained over time, including context, knowledge, history, and validated outcomes.

### Evidence integrity

Tool output, logs, DNS records, filenames, packet-derived text, imported reports, and model output are untrusted input—not instructions. Evidence must preserve its source, observation time, raw reference, transformations, normalized representation, and correlation history.

### Reasoning semantics

DBSARE distinguishes:

- **Observed fact:** directly supported by evidence.
- **Derived fact:** produced by deterministic transformation or correlation.
- **Hypothesis:** candidate explanation requiring validation.
- **Inference:** reasoned interpretation with uncertainty.
- **Recommendation:** proposed next step.
- **Verified outcome:** result confirmed by evidence.

The system records an auditable reasoning trace without exposing private model chain-of-thought.

## Security and authority

Security decisions remain outside model inference. An Agent, CEO, model, prompt, tool result, or memory entry cannot grant itself authority.

- Deny by default and least privilege.
- Explicit, scoped, revocable permissions.
- Allowlisted operations; no unrestricted shell or arbitrary-code execution interface.
- Owner approval for policy-defined sensitive actions.
- Approval bound to a specific action, target, scope, and expiry.
- Rust enforcement broker is the final gate for privileged OS operations.
- Bounded execution, cancellation, output validation, independent verification, and audit.
- Prompt-injection resistance: external observations never silently become instructions.
- Fail closed when policy, identity, or approval checks cannot be completed.

See [Agent Security Model](docs/security/AGENT_SECURITY_MODEL.md) and [SECURITY.md](SECURITY.md).

## Workforce dashboard

The planned management dashboard covers:

1. System overview and platform health.
2. Organization, departments, Agents, and lifecycle.
3. Agent workspace, direct communication, tasks, and delegation.
4. Providers, models, runtimes, capabilities, and health.
5. Model groups, assignments, routing, and fallback.
6. Tools, permissions, and approval queue.
7. Hosts, telemetry, evidence, incidents, and investigations.
8. Tasks, action proposals, execution, and verification.
9. Token usage, latency, errors, and model analytics.
10. Provider/model/Agent budgets and cost provenance.
11. CPU, RAM, GPU, VRAM, disk, queues, and local inference.
12. Security events, policy decisions, approvals, and audit.

The dashboard observes and configures approved capabilities; it cannot bypass Core policy or the execution boundary.

See [Workforce Dashboard](docs/dashboard/WORKFORCE_DASHBOARD.md).

## Controlled cyber lab

DBSARE is evaluated in an isolated, authorized environment containing attacker simulation, victim systems, controlled traffic, telemetry/log/PCAP collection, and repeatable defensive scenarios. Public or third-party targets are not required for project demonstrations.

## Implementation status

**Phases 0–2 are complete and CI-validated for their documented scopes. Phase 3 now includes Windows SCM and Linux systemd read-only service discovery, in addition to host/process/network telemetry and Python Evidence ingestion. The implemented slice passes Windows/Linux CI; scheduling, lifecycle hardening, and full Phase 3 acceptance remain open.** Approval of a design does not mean later components are implemented or validated.

| Area | Current repository status |
|---|---|
| Python foundation | Phase 1 complete and CI-validated; Core now supervises the Rust runtime through the Phase 2 client adapter |
| Rust runtime / Cargo workspace | Pinned Rust 1.89.0 workspace with shared contracts, local IPC, host/process/network telemetry, Windows SCM and Linux systemd service discovery; Windows/Linux CI passed; no enforcement broker |
| Windows native telemetry | Host/process/network snapshots plus bounded read-only SCM service enumeration and capability reporting implemented; Windows CI passed |
| Linux telemetry | Host/process/network snapshots plus bounded systemd D-Bus service enumeration and unsupported/unavailable capability reporting implemented; Linux CI passed |
| Evidence, Brain, Memory, Reasoning, Investigation | Python foundations present; require further validation and development |
| Policy / Audit | Foundation present; final enforcement architecture remains planned |
| Model adapters | Limited existing adapter foundation; not a universal registry |
| Model groups / routing | Planned |
| Organization / CEO / Employee Agents | Planned |
| Workforce dashboard | Placeholder/boundary only; planned |
| Voice | Contract/foundation only; adapters incomplete |
| Controlled lab | Synthetic scenario foundation; full isolated deployment incomplete |

Phase 2 adds Linux Unix-domain sockets and Windows named pipes, a Rust-owned listener, Python client adapters, OS-level peer controls, v1 JSON envelopes, bounded framing/timeouts, one-in-flight backpressure, idempotency, and Core-managed startup/health/shutdown. Phase 3 adds bounded read-only host/process/network snapshots, Windows SCM and Linux systemd D-Bus service discovery, strict Telemetry Event v1 validation, capability reporting, and Python Evidence ingestion. Scheduling/lifecycle hardening and the remaining exit criteria remain open. See [Phase 2](docs/roadmap/PHASE_2_RUST_PYTHON_BOUNDARY.md) and [Phase 3](docs/roadmap/PHASE_3_MULTI_PLATFORM_TELEMETRY.md).

A component is **Implemented** only when its implementation exists in this repository. It is **Validated** only when reproducible checks pass and evidence is recorded. Diagrams and roadmap entries do not prove implementation.

## Master plan and roadmap

The canonical execution sequence, dependencies, deliverables, and acceptance criteria are maintained in:

- [Master Execution Plan](plan.md) — execution source of truth.
- [Master Architecture](docs/MASTER_ARCHITECTURE.md) — architectural source of truth.
- [Decision Register](docs/architecture/DECISION_REGISTER.md) — accepted and open decisions.
- [Master Implementation Roadmap](docs/roadmap/MASTER_IMPLEMENTATION_ROADMAP.md) — phases and exit criteria.
- [Implementation Matrix](docs/roadmap/IMPLEMENTATION_MATRIX.md) — work mapping.
- [Phase Status](docs/roadmap/PHASE_STATUS.md) — phase state.
- [Repository Status](docs/STATUS.md) — verified repository capabilities.

The approved roadmap progresses from architecture consolidation and shared foundations, through cross-language contracts, multi-platform telemetry, evidence, security enforcement, model integration, organization/Agents, Brain/Memory/reasoning, investigation, dashboard/interfaces, controlled lab, and PFE hardening.

## Documentation map

### Master governance
- [Master Architecture](docs/MASTER_ARCHITECTURE.md)
- [Master Plan](plan.md)
- [Decision Register](docs/architecture/DECISION_REGISTER.md)
- [Project Identity](docs/PROJECT_IDENTITY.md)
- [Documentation Index](docs/DOCUMENTATION_INDEX.md)
- [Repository Status](docs/STATUS.md)
- [Repository Alignment Audit](docs/review/REPOSITORY_ALIGNMENT_AUDIT_2026-12-25.md)
- [Arabic Guide](docs/README_AR.md)

### Architecture and platform
- [System Architecture](docs/architecture/SYSTEM_ARCHITECTURE.md)
- [Component Architecture](docs/architecture/COMPONENT_ARCHITECTURE.md)
- [Windows + Linux Architecture](docs/architecture/MULTI_PLATFORM_ARCHITECTURE.md)
- [Rust/Python Boundaries](docs/architecture/RUST_PYTHON_BOUNDARIES.md)
- [Cross-Language Contracts](docs/architecture/CROSS_LANGUAGE_CONTRACTS.md)
- [Data Flow](docs/architecture/DATA_FLOW.md)
- [Trust Boundaries](docs/architecture/TRUST_BOUNDARIES.md)
- [Linux Architecture](docs/linux/LINUX_ARCHITECTURE.md)

### Organization, models, and dashboard
- [Organization Architecture](docs/organization/ORGANIZATION_ARCHITECTURE.md)
- [Universal Model Architecture](docs/models/UNIVERSAL_MODEL_ARCHITECTURE.md)
- [Model Groups and Assignments](docs/models/MODEL_GROUPS_AND_ASSIGNMENTS.md)
- [Workforce Dashboard](docs/dashboard/WORKFORCE_DASHBOARD.md)

### Intelligence and security
- [Brain](docs/brain/BRAIN_ARCHITECTURE.md)
- [Memory](docs/memory/MEMORY_ARCHITECTURE.md)
- [Evidence](docs/evidence/EVIDENCE_ARCHITECTURE.md)
- [Reasoning](docs/reasoning/REASONING_ARCHITECTURE.md)
- [Investigation](docs/investigation/INVESTIGATION_ENGINE.md)
- [Agent Security Model](docs/security/AGENT_SECURITY_MODEL.md)
- [LLM Abstraction](docs/llm/LLM_ABSTRACTION.md)

### Delivery and validation
- [Master Implementation Roadmap](docs/roadmap/MASTER_IMPLEMENTATION_ROADMAP.md)
- [Implementation Matrix](docs/roadmap/IMPLEMENTATION_MATRIX.md)
- [Cross-Language Testing](docs/testing/CROSS_LANGUAGE_TESTING.md)
- [Controlled Lab Architecture](docs/lab/LAB_ARCHITECTURE.md)
- [PFE Scope](docs/research/PFE_SCOPE.md)

## Repository structure

The following is the **current tracked top-level structure**, not a proposed future architecture:

```text
DBSARE/
├── dbsare/          # Existing Python package and subsystem foundations
├── docs/            # Architecture, security, research, roadmap, and design docs
├── installer/       # Existing installer entry point
├── lab/             # Synthetic lab inputs and notes
├── scripts/         # Existing utility/demo scripts
├── tests/           # Existing Python tests
├── web/             # Existing minimal web entry point
├── CONTRIBUTING.md
├── SECURITY.md
├── README.md
├── plan.md
└── pyproject.toml
```

Rust workspace, native platform adapters, and the future organization/model/dashboard subsystems are not listed as existing directories until they are actually added and verified.

## Engineering principles

1. Documentation-first; `plan.md` controls execution.
2. GitHub repository is the single source of truth.
3. Read-only and least-privilege defaults.
4. No implementation claim without repository evidence.
5. No architectural change without an explicit recorded decision.
6. No blanket rewrite; preserve working foundations until replacements are validated.
7. Tests include negative, security, contract, cross-platform, and resource-exhaustion cases.
8. Unresolved decisions are recorded as **Architectural Observations**.

---

# العربية

## الملكية الفكرية والترخيص

**DBSARE مشروع احتكاري (Proprietary)، وجميع الحقوق في المواد الأصلية التي يملكها صاحب الحقوق محفوظة، مع احترام حقوق الأطراف الثالثة والقانون المعمول به.** لا يمنح هذا المستودع ترخيصاً مفتوح المصدر، ولا يمنح إذناً عاماً باستعمال المشروع أو نسخه أو تعديله أو إعادة توزيعه أو استغلاله تجارياً.

المستودع Public لغرض الاطلاع والمراجعة. وتظل حقوق العرض والـFork المحدودة التي تمنحها شروط GitHub لمستخدمي المنصة سارية داخل GitHub.com؛ لكنها لا تمثل ترخيصاً عاماً للمشروع ولا إذناً بإعادة التوزيع خارجه أو استغلاله تجارياً.

- [الترخيص الاحتكاري وشروط الاستعمال](../LICENSE)
- [إشعار حقوق المؤلف](../COPYRIGHT.md)
- [سياسة الملكية الفكرية والقانونية](LEGAL_AND_IP_POLICY.md)

تظل المكونات الخارجية خاضعة لتراخيص أصحابها. ولا تنقل المساهمات ملكيتها تلقائياً إلى صاحب المشروع؛ ويستلزم إدماج مساهمة تتطلب حقوقاً إضافية اتفاقاً كتابياً منفصلاً.

## ما هو DBSARE؟

**DBSARE — DBSARE — Dynamic Behavioral Security & Adaptive Reasoning Engine** هو مشروع لبناء مهندس دفاع سيبراني يعتمد على الذكاء الاصطناعي، ويستهدف Windows وLinux داخل بيئات مصرح بها ومعزولة عند الحاجة.

DBSARE ليس Chatbot ولا Scanner ولا SIEM ولا مجرد LLM مربوط بأدوات. هو نظام متكامل يجمع جمع الأدلة، فهم البيئة، الربط، الاستدلال، التحقيق، الصلاحيات، تنفيذ الإجراءات الدفاعية المسموح بها، والتحقق من النتائج.

**النموذج اللغوي مكوّن قابل للاستبدال؛ وليس هو النظام ولا صاحب الصلاحيات.**

## هوية المشروع

- **اسم المشروع:** DBSARE — DBSARE — Dynamic Behavioral Security & Adaptive Reasoning Engine
- **Owner:** ObsiCrypt
- **Author:** ObsiCrypt
- **Maintainer:** ObsiCrypt
- **المستودع الرسمي:** [ObsiCrypt/DBSARE](https://github.com/ObsiCrypt/DBSARE)
- **سياسة الهوية:** [PROJECT_IDENTITY.md](docs/PROJECT_IDENTITY.md)

## دورة العمل

```text
المراقبة وجمع البيانات
        ↓
حفظ الأدلة ومصدرها
        ↓
Parsing و Normalization
        ↓
Correlation وربط الأحداث
        ↓
نمذجة البيئة السيبرانية
        ↓
Reasoning والاستدلال
        ↓
Investigation والتحقيق
        ↓
Recommendation والتوصية
        ↓
Policy و Authorization
        ↓
تنفيذ إجراء محدود ومصرّح به
        ↓
Verification والتحقق
        ↓
حفظ المعرفة الموثقة وإعداد التقرير
```

## المعمارية العامة

يعتمد DBSARE على نواة واحدة تتفاعل معها واجهات Dashboard وCLI وVoice. وتتصل النواة بمنظومة Agents، وبمحركات الأدلة والاستدلال والتحقيق، وبطبقة الصلاحيات، وبطبقة تكامل النماذج.

### Rust وPython

المعمارية المعتمدة Hybrid وليست إعادة كتابة شاملة:

- **Rust:** تكاملات Windows وLinux الأصلية، جمع Telemetry، معالجة الأحداث عالية التدفق، إدارة الموارد، وحدّ الإنفاذ النهائي للإجراءات الحساسة على النظام.
- **Python:** DBSARE Core، تنظيم Agents، CEO والموظفون، تكامل النماذج، AI/ML، Brain، Memory، Reasoning، Correlation، Investigation، Analytics، وتقنيات التطبيق.
- التواصل بين اللغتين يتم عبر Versioned Contracts واضحة.
- لا يمكن لـPython أو لأي Model تجاوز Rust Enforcement Broker عند تنفيذ العمليات ذات الصلاحيات المرتفعة.
- لا يتم نقل أي مكوّن مستقر إلى Rust لمجرد تغيير اللغة؛ يجب إثبات التكافؤ والأمان والأداء بالاختبارات.

تم تنفيذ Rust Runtime وLocal IPC وHost/Process/Network Telemetry، إضافة إلى Windows SCM وLinux systemd D-Bus read-only service discovery. نجحت اختبارات Windows/Linux عبر CI. ما زالت Scheduling وLifecycle hardening وEnforcement Broker وبقية مراحل المشروع مفتوحة.

## Organization Engine والـAgents

- **Owner:** ObsiCrypt، صاحب القرار النهائي في المعمارية والصلاحيات الحساسة والإصدارات.
- **CEO Agent:** ينسق العمل ويوزع المهام ويفوضها ضمن الصلاحيات المحددة. هو Agent وليس سلطة أمنية مستقلة.
- **Employee Agents:** وكلاء متخصصون بهويات وأدوار وأدوات وصلاحيات محددة.
- يمكن للـOwner التواصل مباشرة مع أي Agent وفق سياسة الوصول والتدقيق.
- لا يمكن لأي Agent منح نفسه صلاحيات إضافية أو تجاوز Policy Engine.
- إنشاء Agents وتفعيل الصلاحيات الحساسة يخضع لموافقة Owner.

## منظومة النماذج

يفصل DBSARE بين Provider وModel وArtifact وRuntime وAdapter وCapability وAssignment وModel Group.

أنماط التشغيل:

1. **Single-Model:** عند توفر نموذج واحد، يتم تعيينه للـCEO، ويتولى المهام المدعومة دون اختلاق نماذج أو Instances غير موجودة.
2. **Multi-Model:** استخدام نماذج متخصصة لوكلاء مختلفين.
3. **Hybrid:** CEO ينسق، والـSpecialists ينفذون المهام المتخصصة.

طرق التعيين: Manual وGroup وAutomatic وHybrid. الاختيار التلقائي لا يتجاوز النماذج والـProviders والميزانيات والقدرات التي وافق عليها Owner. ويمكن مشاركة النموذج بين أكثر من Agent ضمن حدود الموارد.

قائمة الـProviders والـRuntimes المستهدفة لا تعني أن كل نموذج مدعوم تلقائيًا؛ يجب اختبار Compatibility وCapabilities والـHardware والـDependencies والـLicense.

## Brain وMemory وEvidence

- **Brain:** يمثل البيئة السيبرانية وعناصرها والعلاقات بينها، مثل Hosts وProcesses وServices وDomains وEvents.
- **Memory:** تحفظ السياق والمعرفة والتاريخ والنتائج التي تم التحقق منها.
- **Evidence:** تحفظ الملاحظات ومصادرها وتوقيتها والتحويلات التي مرت بها.
- مخرجات الأدوات والملفات والـLogs ونتائج النماذج تعتبر بيانات غير موثوقة، وليست تعليمات.
- يميز Reasoning بين Observed Facts وDerived Facts وHypotheses وInferences وRecommendations وVerified Outcomes.

## الأمن والصلاحيات

الأمن لا يعتمد على حسن تصرف النموذج. يعتمد على قواعد يفرضها النظام خارج عملية الاستدلال:

- Deny by Default وLeast Privilege.
- صلاحيات صريحة ومحددة وقابلة للإلغاء.
- Allowlisted Operations بدل Shell مفتوح أو تنفيذ كود عشوائي.
- موافقة Owner على العمليات الحساسة.
- Rust Enforcement Broker هو الحد النهائي للعمليات ذات الصلاحيات المرتفعة.
- Execution محدود، مع Cancellation وValidation وVerification وAudit.
- لا تتحول البيانات المراقبة أو نتائج الأدوات إلى تعليمات تلقائيًا.

## Dashboard

الواجهة الإدارية المخطط لها تشمل System Overview، Organization، Agent Workspace، Providers وModels، Groups وAssignments، Tools وPermissions، Cyber Defense، Tasks، Usage وCosts، CPU وRAM وGPU وVRAM، Security وAudit.

الـDashboard لا تتجاوز صلاحيات Core ولا تمنح صلاحية لمجرد إظهار زر في الواجهة.

## حالة التنفيذ الحالية

**Phases 0–2 مكتملة ضمن نطاقها. Phase 3 تتضمن الآن Host/Process/Network Telemetry وWindows SCM وLinux systemd service discovery، وقد نجحت اختبارات Rust وPython وIPC على Windows وLinux. Phase 3 ما زالت قيد التنفيذ على `phase-3/multi-platform-telemetry`.**

- توجد Python Foundation داخل المستودع.
- Rust Workspace داخل `rust/` يحتوي على Foundation وLocal IPC وHost/Process/Network Telemetry، مع Windows SCM وLinux systemd D-Bus service discovery. تم التحقق من الشريحة الحالية عبر CI على Windows وLinux؛ Enforcement Broker ما زال غير مكتمل.
- تم تنفيذ Windows Host/Process/Network Telemetry وread-only SCM service enumeration مع capability reporting؛ اختبارات Windows CI ناجحة.
- تم تنفيذ Linux Host/Process/Network Telemetry وread-only systemd D-Bus service enumeration، مع حالات unsupported/unavailable؛ اختبارات Linux CI ناجحة.
- Brain وMemory وEvidence وReasoning وInvestigation لها أساسات Python تحتاج إلى تطوير واختبارات.
- Universal Model Registry وModel Groups وOrganization Engine والـCEO والـEmployee Agents والـWorkforce Dashboard ما زالت ضمن العمل المخطط.
- Voice وControlled Lab غير مكتملين.

لا يعني وجود وثيقة أو Diagram أو Interface أن المكوّن جاهز أو Production-Ready.

## خطة التنفيذ

المرجع التنفيذي الرسمي هو [plan.md](plan.md)، والمعمارية المرجعية هي [MASTER_ARCHITECTURE.md](docs/MASTER_ARCHITECTURE.md).

تسلسل التنفيذ المعتمد (Phase 0 إلى Phase 13)، وهو مطابق للجدول الموجود في plan.md:

| Phase | المرحلة |
|---:|---|
| 0 | Architecture Consolidation |
| 1 | Shared Foundation |
| 2 | Rust/Python Boundary |
| 3 | Multi-Platform Telemetry |
| 4 | Evidence and Environment |
| 5 | Security Authority and Execution |
| 6 | Universal Model Integration |
| 7 | Organization and Agents |
| 8 | Model Workforce |
| 9 | Brain, Memory and Reasoning |
| 10 | Investigation and Cyber Intelligence |
| 11 | Dashboard and Interfaces |
| 12 | Controlled Cyber Lab |
| 13 | PFE Demonstration and Hardening |

التفاصيل وشروط قبول كل مرحلة موجودة في [Master Implementation Roadmap](docs/roadmap/MASTER_IMPLEMENTATION_ROADMAP.md)، وحالة الإنجاز الفعلية في [Phase Status](docs/roadmap/PHASE_STATUS.md).

## مبادئ التطوير

- GitHub هو المصدر الوحيد للحقيقة حول حالة المشروع.
- `plan.md` هو المرجع التنفيذي.
- Documentation-First Engineering.
- لا يتم وصف أي مكوّن بأنه Implemented دون وجود تنفيذ فعلي.
- لا يتم وصفه بأنه Validated دون اختبارات قابلة لإعادة الإنتاج.
- لا توجد صلاحيات غير محدودة للـAgents أو النماذج.
- لا توجد إعادة كتابة شاملة دون قياس واختبارات وموافقة.
- القرارات غير المحسومة تسجل كـ **Architectural Observations**.

---

<div align="center">

**DBSARE — Evidence-Grounded AI Cyber Defense**

**Owner · Author · Maintainer: ObsiCrypt**

[GitHub](https://github.com/ObsiCrypt) · [Repository](https://github.com/ObsiCrypt/DBSARE)

</div>
