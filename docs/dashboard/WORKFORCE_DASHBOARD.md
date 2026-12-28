# DBSARE Workforce and Operations Dashboard

**Status:** Approved target architecture; implementation planned

## 1. Purpose

Provide one management surface for the cybersecurity system and AI workforce. The dashboard observes and configures approved capabilities; it never bypasses the Core or enforcement broker.

## 2. Main sections

1. System Overview — platform health, telemetry, agents, models, tasks, incidents, resource state.
2. Organization — Owner view, CEO, departments, employees, roles, lifecycle.
3. Agent Workspace — direct conversations, assigned tasks, delegation, results, scoped context.
4. Providers and Models — provider setup, runtime, model identity, capabilities, health.
5. Model Groups and Assignments — manual/group/automatic/hybrid strategy, primary/fallback.
6. Tools and Permissions — tool registry, permission requests, grants, approval queue.
7. Cyber Defense — hosts, services, evidence, alerts, investigations, timelines, Brain.
8. Tasks and Execution — task state, parent/child relationships, action proposals, verification.
9. Usage and Analytics — token usage, latency, errors, throughput, model quality metrics.
10. Costs and Budgets — budgets by provider/model/agent/department/company; estimates versus invoices.
11. Resources — CPU, RAM, GPU, VRAM, disk, queues, local inference processes.
12. Security and Audit — access history, policy decisions, approvals, execution events, integrity status.

## 3. Model metrics

Capture provider, model, runtime, Agent, task, request, timestamps, input/output/cached tokens where reported, time-to-first-token, total latency, throughput, error category, retry/fallback, and usage provenance.

## 4. Cost semantics

Display Provider-reported, Estimated, Invoice-confirmed, or Unknown. Do not invent cost when price or usage data is missing. Local resource consumption is not equivalent to provider billing.

## 5. Controls

Dashboard actions use authenticated APIs, explicit permissions, audit events, and approval gates. UI visibility does not imply permission. Secret values are write-only/masked after storage.

## 6. Responsiveness and accessibility

Support desktop-first administration and a usable narrow-screen view. Show capability limitations and degraded states clearly. Do not hide denied or failed actions.
