---
title: "kb: açık işler"
ikon: 🗂️
ozet: knowledge-bank deposunda bekleyen küçük işler.
---

**Yalnız açık işleri ve kabul koşullarını izle.**

Hedef: `knowledge-bank` deposundaki `main` dalı. Yollar depo köküne göredir. Tamamlanan işin satırı silinir; davranışı artık testler anlatır.

## Takip işleri

D1 (alt sistem başına kod deposu) birleştikten sonra açıldı.

- **`rules.md` güncellemesi:** `clean-software-concerns/rules.md` satır 14, 16–18 ve 113–114 `x-repo`'yu yalnız `index.md`'de tanımlıyor ve `stale`'in `index.md`'de `x-repo`/`x-commit` yoksa hata verdiğini söylüyor. Alt sistemin kendi `x-repo`/`x-branch`/`x-commit` değerini, commit çifti kuralını ve `x-commit`'in tırnaklı yazılmasını anlatacak şekilde güncellenir.
- **`-` ile başlayan `x-commit`:** `git diff ... <commit> HEAD --` çağrısında `-` ile başlayan değer seçenek sayılır (`crates/code/src/git.rs`). Alt sistem alanları bu değeri yazanları artırdı. Küçük ayrı iş: böyle bir değeri reddet ya da `--end-of-options` kullan.
