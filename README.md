# knowledge-bank

**Birbirine bağlı Markdown sayfalarını bir bilgi grafı olarak sorgulayan `kb` aracı.**

Konudan bağımsızdır: kitap notları, bir projenin yazılım kaygıları ya da başka bir konu bir banka olabilir. Banka düz md dosyalarından oluşur; `kb` onu her dizinden adıyla sorgular.

## Kurulum

Gerekenler: Rust 1.88 ya da üstü ve `git`. HTML üreten `render` komutu için ayrıca [notion-page](https://github.com/saadettinBerber/notion-styles-page) kurulu olmalı.

1. Aracı kur:

   ```bash
   git clone https://github.com/saadettinBerber/knowledge-bank.git
   cd knowledge-bank
   cargo install --path crates/cli --locked
   ```

2. Bir md klasörünü banka olarak bağla. Bağlantının adı bankanın adı olur:

   ```bash
   mkdir -p ~/.local/share/knowledge-bank
   ln -s /path/to/notes ~/.local/share/knowledge-bank/notes
   ```

   `XDG_DATA_HOME` tanımlıysa klasör `$XDG_DATA_HOME/knowledge-bank` olur.

3. Dene: `kb notes top`

4. İsteğe bağlı, ajanlar için skill. Komutları `knowledge-bank` klasöründe çalıştır:

   ```bash
   mkdir -p ~/.claude/skills ~/.agents/skills
   ln -s "$PWD/skills/kb" ~/.claude/skills/kb   # Claude Code
   ln -s "$PWD/skills/kb" ~/.agents/skills/kb   # Codex
   ```

### Güncelleme uyarısı

Git deposundan kurulan `kb`, başarılı bir komuttan sonra derlendiği commit'i GitHub'daki `main` dalıyla karşılaştırır. `main` ilerideyse güncelleyene kadar her başarılı komutta `stderr` üzerinden uyarı verir. Yalnızca belge değişiklikleri de uyarıyı tetikleyebilir. `--json` dahil komutun standart çıktısı ve çıkış kodu değişmez.

Güncellemek için `knowledge-bank` deposunun `main` dalında çalıştırın.

```bash
git pull --ff-only
cargo install --path crates/cli --locked --force
```

Kontrol için `curl` gerekir. GitHub'a yalnızca aracın commit kimliğiyle karşılaştırma isteği gider. Banka adı, sorgu ve sayfa içeriği gönderilmez. İstek en fazla iki saniye bekler. Başarısız denemeler dahil sonuçlar bir saat boyunca `$XDG_CACHE_HOME/knowledge-bank` altında saklanır. Varsayılan konum `~/.cache/knowledge-bank` dizinidir. Çevrimdışıyken veya derlemenin commit kimliği bilinmiyorsa araç çalışmaya devam eder.

Kontrolü ve uyarıları kapatmak için `KB_NO_UPDATE_CHECK=1` ayarlayın. Örneğin `KB_NO_UPDATE_CHECK=1 kb notes top` yalnızca o çağrıda kontrolü kapatır.

## Banka biçimi

- **Düğüm:** Frontmatter'ında `type` olan her md dosyası. Kimliği, bankaya göre yolunun `.md`'siz hâlidir: `clean-code/error-handling`.
- **Ağaç:** Bir klasörün kendi düğümü `overview.md`'dir ve klasördeki öbür düğümlerin üst düğümü odur.
- **İlişkiler:** `## İlişkiler` başlığı altında, her satırda bir tür:

  ```md
  ## İlişkiler

  - **cites:** [Error handling](../clean-code/error-handling.md) — Pages 110 to 112.
  ```

- **Okunmayanlar:** Gizli klasörler (ör. `.drafts`) ve kökteki `html/`. `render` çıktısını `html/` klasörüne yazar.
- **Görünüm:** `render` bankayı `index.md` frontmatter'ındaki `x-view` ile çizer: `software-concerns` (yazılmazsa bu) ya da `principles`. Bilinmeyen bir değer hatadır.
- **Kod bağlantısı:** `index.md` frontmatter'ında `x-repo` (kod deposunun kökü) ve `x-commit` (sayfaların doğrulandığı commit, tırnak içinde) varsa `stale` çalışır. Düğümler kodu `x-paths` listesiyle ve metindeki `` `XxxTest` `` adlarıyla gösterir.
- **Alt sistemin deposu:** Bir alt sistemin `overview.md` dosyası (`type: Subsystem`) kendi `x-repo`, `x-branch` ve `x-commit` değerlerini taşıyabilir; altındaki her düğüm o depoya göre denetlenir, `x-paths` yolları o deponun köküne göredir. `x-repo` yazan alt sistem `x-commit` da yazmalıdır (tırnak içinde), yoksa `no_commit` hatası verilir ve yarım yapılandırılmış alt sistem bankanın bütün `stale`'ini durdurur. `x-branch` yalnız bilgidir: `kb` onu bir karar için okumaz ve `render` alt sistem sayfasında kaynak kutusu göstermez (kutu yalnız `index.md`'de çıkar).
- **Hangi sayfa hangi depoyu kullanır:** En yakın `type: Subsystem` `overview` geçerlidir; `Area` gibi başka bir `overview`'ın alanları ve kök `overview.md` yok sayılır. `x-repo` yazmayan alt sistem `index.md`'nin deposunu ve commit'ini kullanır, yalnız `x-commit` yazan alt sistem `index.md`'nin deposunu kendi commit'iyle denetler. İç alt sistem dıştakinden alan devralmaz; hiçbir alt sistemde olmayan sayfa `index.md`'yi kullanır. Aynı depoyu iki farklı yazımla gösteren banka iki ayrı depo sayar. Hata iletileri değişti, hata kodları aynı.

## Komutlar

| Komut | Ne verir? |
|---|---|
| `kb <banka> top [sayı]` | En çok dayanılan düğümler (PageRank); varsayılan 5. |
| `kb <banka> search "<metin>" [sayı]` | Başlığında, açıklamasında ya da sayfasında metin geçen düğümler; varsayılan 20. |
| `kb <banka> list [sayı]` | Kimliğe göre sıralı düğümler; varsayılan 20. |
| `kb <banka> show <kimlik>` | Bir düğümün türü, başlığı, açıklaması ve üst düğümü. |
| `kb <banka> show <kimlik> --full` | YAML başlığı dahil Markdown dosyasının tamamı. |
| `kb <banka> depends-on <kimlik>` | Düğümün dayandıkları. |
| `kb <banka> dependents <kimlik>` | Düğüme dayananlar, yani değişince etkilenenler. |
| `kb <banka> children <kimlik>` | Klasör ağacında düğümün altındakiler. |
| `kb <banka> missing` | İlişkilerde adı geçen ama yazılmamış düğümler. |
| `kb <banka> stale [sayı]` | Kendi deposunda `x-commit`'inden bu yana kodu değişen düğümler ve hangi alt sistemde olurlarsa olsunlar onlara dayananlar. |
| `kb <banka> render` | Notion stilinde sayfaları ve internetsiz grafiği (`html/graph.html`) yeniden üretir. |

- **JSON:** Her komuta `--json` eklenebilir. `kb tools`, komutları MCP araç tanımı biçiminde verir.
- **Sınır:** Bir sayı sınırına takılan komut kalanı bildirir; hepsini görmek için daha büyük bir sayı verilir.

### Bir düğümün tamamını okuma

`search` ile bulduğun kimliği `show` komutuna ver. Örneğin `notes` bankasındaki `clean-code/error-handling` düğümünü şu komutlarla okuyabilirsin.

```bash
kb notes show clean-code/error-handling               # Özet
kb notes show clean-code/error-handling --full        # Dosyanın özgün metni
kb notes show clean-code/error-handling --full --json # Özet ve tam metin
```

`--full --json` özet alanlarını korur ve tam metni `markdown` alanına ekler. Henüz yazılmamış bir ilişki hedefi için `status` değeri `not written yet` olur ve `markdown` alanı bulunmaz. Bankanın tanımadığı bir kimlik `not_found` hatası verir.

## Yapı

Heksagonal: çekirdek değişmez, geri kalan her şey onun çevresinde.

- `crates/core`: Düğüm, ilişki, graf ve sorgular (PageRank dahil). Dış bağımlılığı yok.
- `crates/markdown`: md klasörünü okuyup grafı kurar.
- `crates/code`: Kod yollarını ve eskimeyi git ile denetler.
- `crates/render`: Konudan bağımsız sayfa ve graf üretimi: sıralama, yerleşim, HTML ve notion-page akışı.
- `crates/software-concerns`: Yazılım kaygıları bankasının sayfaları ve grafı.
- `crates/principles`: İlke bankasının sayfaları ve mavi tonlarındaki grafı.
- `crates/cli`: `kb` komutu.

Testler: `cargo test`

## Lisans

MIT
