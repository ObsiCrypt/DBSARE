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

المعمارية معتمدة، لكن هذا لا يعني أن جميع مكوّناتها مبرمجة.

- Phase 1 Shared Foundation مكتملة ومتحقق منها على فرع `phase-1/shared-foundation` عبر CI على Windows وLinux وPython 3.10–3.12 وRust 1.85.0.
- اكتملت Python primitives للـIDs وCorrelation وConfiguration validation وStructured Logging مع redaction للـfields والرسائل وError/Health/Audit schemas وCore Lifecycle.
- أضيف Rust Workspace أولي مع UUIDv4 validation وError/Audit Event v1 JSON serializers؛ نفس fixtures تُختبر في Python وRust. Health report ما زال Python-produced.
- Windows Native Telemetry غير منفذة.
- Linux Telemetry ما زالت محدودة.
- Organization Engine وModel Groups وUniversal Registry مخططة.
- Dashboard الحالية ليست واجهة إنتاجية متكاملة.
- Phase 1 CI: Python 6/6 وRust 2/2 على Push وPull Request. لا تُعتبر ميزات المراحل اللاحقة Validated إلا بعد نجاح اختبارات قابلة لإعادة الإنتاج وتسجيل الدليل.

## 10. قواعد التطوير

1. plan.md هو مصدر الحقيقة للتنفيذ.
2. GitHub هو مصدر الحقيقة لحالة المشروع.
3. لا حذف أو إعادة كتابة شاملة دون إثبات الحاجة.
4. لا تنفيذ لأفعال حساسة دون صلاحية وموافقة مطلوبة.
5. كل مكوّن جديد يحتاج إلى Contracts وTests مناسبة.
6. كل تعارض معماري يُسجل تحت **Architectural Observation** ويُحل قبل التوسع.

**الهوية الرسمية:** Owner / Author / Maintainer — ObsiCrypt.
