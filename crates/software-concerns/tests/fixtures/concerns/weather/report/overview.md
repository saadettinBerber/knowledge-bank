---
type: Concern
title: Günlük rapor
description: Günün ölçümlerini tek bir özette toplar.
tags: [weather]
x-owner: example-core
x-layer: domain
x-paths:
  - src/Report.java
  - src/gone
generated: { by: "claude/opus-5.5", at: "2026-11-28" }
verified: { by: "human:someone", at: "2026-11-28T10:00:00Z" }
status: stable
---

## Sorumluluk

| Komut | Sonuç |
|---|---|
| `daily` | özet |

## Kanıt

`ReportTest` ve `GoneTest` gösterir.
