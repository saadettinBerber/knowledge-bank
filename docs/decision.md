---
title: "kb alt sistem başına kod deposu: açık işler"
ikon: 🗂️
ozet: Alt sistemin overview.md dosyası kendi x-repo, x-branch ve x-commit değerini taşır; render ve stale her düğümü kendi deposuna göre denetler.
---

**Yalnız açık işleri, kabul koşullarını ve çalışma sırasını izle.**

Hedef: `knowledge-bank` deposundaki `main` dalı. Yollar depo köküne göredir. Bulgu: [plans/research.md](plans/research.md). Rustory'nin `docs/decision.md` dosyasındaki D1 satırı bu işin kaynağıdır; buradaki `D1` aynı iştir.

<details>
<summary>Yapılacak işler</summary>

| Ne yapılacak? | Yapıldı mı? |
|---|---|
| **D1:** Bir alt sistemin `overview.md` dosyası (`type: Subsystem`) kendi `x-repo`, `x-branch` ve `x-commit` değerini taşıyabilir; o klasörün altındaki her düğümün `x-paths` yolları ve test adları o depoya göre denetlenir, `stale` o alt sistemin `x-commit` değerini o deponun `HEAD`'iyle karşılaştırır, `index.md` değerleri alt sistemin yazmadığı alanlar için varsayılan kalır; `x-repo` yazan alt sistem `x-commit` da yazmalıdır, yoksa `no_commit` hatası. Kabul: iki farklı depoya bakan iki alt sistemli bankada `kb <banka> render` eksik yolu doğru depoya göre uyarır; `kb <banka> stale` bayat düğümün kendisini yalnız dosyası kendi deposunda değişen düğümlerden seçer (öbür depodaki değişiklik başka alt sistemin düğümünü bayat yapmaz), o düğümlere doğrudan dayananları ise hangi alt sistemde olurlarsa olsunlar `depends-on` olarak listeler; `rpb` bankasının `render` ve `stale` çıktısı değişmez. [Plan](plans/D1.md) | Yapılmadı |

</details>

<details>
<summary>Çalışma sırası ve paralel işler</summary>

| Sıra / grup | İş | Ön koşul | Dal / worktree | Dosya sahipliği |
|---|---|---|---|---|
| 1 — sıralı | D1 | Plan onayı | `feat/alt-sistem-deposu` → `.` | `crates/markdown/src/bank.rs`, `crates/markdown/tests/`, `crates/code/src/{source,escape,git,check,stale,lib}.rs`, `crates/code/tests/`, `crates/cli/src/{main,tools,launch}.rs`, `crates/cli/tests/`, `README.md`, `skills/kb/SKILL.md` |

Tek iş var, paralel grup yok. İş tek dosya kümesine dokunur (`source.rs` çözümlemesini `check.rs`, `git.rs`, `stale.rs` ve `main.rs` kullanır); dokuz yolculuk (Y1–Y9) birbirinin çıktısını kullandığı için sıralıdır ve her yolculuğun sonunda çalışma alanı derlenir ve testler geçer.

Commit iletileri Conventional Commits biçiminde ve Türkçedir (`git log` gibi): örneğin `feat(code): alt sistem overview'ı kendi x-repo ve x-commit değerini taşıyabilir`.

</details>

Tamamlanan işin satırı iki tablodan, plan dosyası da `plans/` klasöründen silinir. Davranışı artık testler anlatır.

## Takip işleri

D1 kapsamında değil; D1 birleştikten sonra yapılır.

- **`rules.md` güncellemesi:** `clean-software-concerns/rules.md` satır 14, 16–18 ve 113–114 `x-repo`'yu yalnız `index.md`'de tanımlıyor ve `stale`'in `index.md`'de `x-repo`/`x-commit` yoksa hata verdiğini söylüyor. Alt sistemin kendi `x-repo`/`x-branch`/`x-commit` değerini, commit çifti kuralını ve `x-commit`'in tırnaklı yazılmasını anlatacak şekilde güncellenir. O depo bu işte düzenlenmez.
- **`-` ile başlayan `x-commit`:** `git diff ... <commit> HEAD --` çağrısında `-` ile başlayan değer seçenek sayılır (`git.rs:54`). Bugün de böyle; alt sistem alanları yazanları artırır. Küçük ayrı iş: böyle bir değeri reddet ya da `--end-of-options` kullan.
