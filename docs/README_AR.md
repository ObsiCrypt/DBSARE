# DBSARE — الدليل العربي المختصر

**المالك:** ObsiCrypt  
**المؤلف:** ObsiCrypt  
**المشرف على المشروع:** ObsiCrypt  
**المستودع الرسمي:** [ObsiCrypt/DBSARE](https://github.com/ObsiCrypt/DBSARE)

## 1. تعريف المشروع

DBSARE — DeepBlackStone Adaptive Reasoning Engine هو مشروع لبناء **AI Cyber Defense Engineer** يعمل داخل بيئات مصرح بها ومراقبة. ليس Chatbot أو Scanner أو SIEM أو مجرد LLM مربوط بأدوات.

النظام يجمع Telemetry، ويحافظ على Evidence ومصدرها، ويمثّل البيئة السيبرانية، ويربط الأحداث، ويستدل مع إظهار عدم اليقين، ويجري التحقيقات، ويقترح إجراءات دفاعية محدودة، ثم يتحقق من النتائج وينشئ تقارير قابلة للتدقيق.

**الـGitHub Repository هو المصدر الوحيد للحقيقة حول حالة المشروع.**  
الـArchitecture المعتمدة موجودة في [MASTER_ARCHITECTURE.md](MASTER_ARCHITECTURE.md)، وخطة التنفيذ الرسمية في [plan.md](../plan.md).

## 2. المنصات واللغات

Windows وLinux منصتان أساسيتان، وليستا إحداهما إضافة ثانوية للأخرى.

| Rust | Python |
|---|---|
| Native Windows/Linux adapters | Core وApplication Orchestration |
| Event ingestion وbuffering وfiltering | Organization وAgents |
| OS integration وresource supervision | Model Providers وRuntimes وAdapters |
| Evidence integrity primitives عند الحاجة | Brain وMemory وReasoning وInvestigation |
| Final privileged execution broker | AI/ML وAnalytics وReports وDashboard Backend |

لا توجد إعادة كتابة شاملة. نحافظ على Python foundation، ولا ننقل أي مكوّن إلى Rust إلا بعد تعريف Versioned Contract واختبارات Parity وSecurity وPerformance.

## 3. Organization Engine

- **Owner:** ObsiCrypt، صاحب القرار النهائي.
- **CEO Agent:** ينسّق المهام ويوزّع العمل، لكنه ليس Security Authority.
- **Employee Agents:** اختصاصيون بهوية وصلاحيات ومسؤوليات مستقلة عن Model المستخدم.
- يمكن للمالك التواصل مباشرة مع أي Agent حسب السياسة.
- CEO لا يمنح صلاحيات لنفسه أو لغيره.
- إنشاء Agents جدد والصلاحيات الحساسة يخضع لموافقة Owner.

## 4. Universal Model Integration

تُفصل Provider وModel وArtifact وRuntime وAdapter وCapability وAssignment عن بعضها.

أنماط التشغيل:

1. **Single-Model:** موديل واحد للـCEO يتكفّل بالوظائف المدعومة دون إنشاء موديلات وهمية.
2. **Multi-Model:** موديلات متخصصة لمهام أو Agents مختلفة.
3. **Hybrid:** CEO ينسّق، مع الاستعانة بموديلات متخصصة عند الحاجة.

Model Groups وAssignments تدعم Manual وGroup-Based وAutomatic وHybrid. التوافق لا يُفترض تلقائيًا؛ يجب اختبار Runtime وFormat وDependencies وCapabilities وHardware.

## 5. Brain وMemory وEvidence

- **Brain:** تمثيل البيئة السيبرانية والكيانات والعلاقات.
- **Memory:** الاحتفاظ بالسياق والمعرفة والتاريخ والنتائج الموثقة.
- **Evidence:** بيانات أصلية أو مطبّعة مع Source وTimestamp وProvenance وIntegrity.
- **Correlation:** ربط الأدلة والأحداث وفق علاقات مدعومة.
- **Reasoning:** التمييز بين Observed Facts وDerived Facts وHypotheses وInferences وRecommendations وVerified Outcomes.
- **Investigation:** دورة تحقيق قابلة للتتبع والتحقق.

## 6. Security Architecture

الأمن والصلاحيات خارج سلطة الـLLM والـAgents:

- Deny by Default.
- Least Privilege.
- Observation منفصلة عن Modification.
- Explicit Scoped Permissions.
- Owner Approval للأفعال الحساسة.
- Allowlisted Bounded Actions.
- Rust Enforcement Broker كحاجز نهائي للعمليات الحساسة على النظام.
- Audit وVerification.
- Fail Closed عند تعذّر التحقق من الصلاحيات.

## 7. Dashboard

الواجهة الإدارية المخططة تشمل:

- Overview وPlatform Health.
- Organization وAgents وTasks.
- Providers وModels وRuntimes.
- Model Groups وAssignments.
- Tools وPermissions وApproval Queue.
- Telemetry وEvidence وInvestigations.
- Brain وMemory.
- Tokens وUsage وBudgets وCosts.
- CPU وRAM وGPU وVRAM.
- Security وAudit.

الـDashboard لا تتجاوز Core Policy أو Enforcement Broker.

## 8. خطة التنفيذ

الترتيب الرسمي الوحيد هو الموجود في plan.md:

| Phase | المرحلة المعتمدة |
|---:|---|
| 0 | Architecture consolidation |
| 1 | Shared foundation |
| 2 | Rust/Python boundary |
| 3 | Multi-platform telemetry |
| 4 | Evidence and environment |
| 5 | Security authority and execution |
| 6 | Universal model integration |
| 7 | Organization and agents |
| 8 | Model workforce |
| 9 | Brain, Memory and reasoning |
| 10 | Investigation and cyber intelligence |
| 11 | Dashboard and interfaces |
| 12 | Controlled cyber lab |
| 13 | PFE demonstration and hardening |

حالة كل مرحلة موثقة في [PHASE_STATUS.md](roadmap/PHASE_STATUS.md).

## 9. حالة التنفيذ

Phases 0–2 مكتملة ومتحقق منها عبر CI ضمن نطاق كل مرحلة. Phase 3 — Multi-Platform Telemetry قيد التنفيذ، وتشمل الآن Windows SCM وLinux systemd D-Bus read-only service discovery.

- Phase 1 Shared Foundation مكتملة: IDs وCorrelation وObserve-only Configuration وStructured Logging وError/Health/Audit Contracts وCore Lifecycle.
- Phase 2 Rust/Python Boundary مكتملة ضمن نطاق Local Observe-only IPC.
- Rust يمتلك Listener على Linux باستخدام Unix Domain Sockets وعلى Windows باستخدام Named Pipes.
- Python Core يتصل بالـRust Runtime عبر Client Adapter؛ Windows يستخدم Windows API عبر `ctypes`، وLinux يستخدم `socket.AF_UNIX`.
- توجد OS-level peer controls وVersioned JSON Envelope v1 وFrame Limit بحجم 1 MiB وTimeouts وBackpressure وIdempotency.
- Core يدير Startup وHealth Checks وGraceful Shutdown للـRust Runtime.
- CI تحقق من Python وRust وCross-language IPC على Windows وLinux.
- تم تنفيذ Rust collectors لقراءة Host وProcess وNetwork snapshots، إضافة إلى Windows SCM وLinux systemd D-Bus read-only service discovery وCapability Events. نجحت اختبارات Rust وPython وIPC على Windows وLinux. ما زالت Scheduling وLifecycle hardening وبعض اختبارات Timeout/Truncation/Permission Denial مفتوحة.
- Rust MSRV الحالي هو 1.89.0، موثق في ADR-016 لدعم bounded systemd D-Bus method calls.
- Rust Enforcement Broker غير منفذ؛ لا توجد عمليات OS تعديلية أو Privileged ضمن IPC الحالي.
- Brain وMemory وEvidence وReasoning وInvestigation لديها أساسات Python تحتاج إلى تطوير واختبارات إضافية.
- Universal Model Registry وModel Groups وOrganization Engine والـCEO والـEmployee Agents والـWorkforce Dashboard ما زالت ضمن المراحل اللاحقة.
- Voice وControlled Lab غير مكتملين.

التفاصيل والأدلة في [Phase Status](roadmap/PHASE_STATUS.md) و[Phase 2 Acceptance](roadmap/PHASE_2_RUST_PYTHON_BOUNDARY.md) و[Phase 3 Telemetry Plan](roadmap/PHASE_3_MULTI_PLATFORM_TELEMETRY.md) و[ADR-015](architecture/ADR-015-TELEMETRY-EVENT-CONTRACT.md).

## 10. قواعد التطوير

1. plan.md هو مصدر الحقيقة للتنفيذ.
2. GitHub هو مصدر الحقيقة لحالة المشروع.
3. لا حذف أو إعادة كتابة شاملة دون إثبات الحاجة.
4. لا تنفيذ لأفعال حساسة دون صلاحية وموافقة مطلوبة.
5. كل مكوّن جديد يحتاج إلى Contracts وTests مناسبة.
6. كل تعارض معماري يُسجل تحت **Architectural Observation** ويُحل قبل التوسع.

**الهوية الرسمية:** Owner / Author / Maintainer — ObsiCrypt.
