---
title: Alt sistem başına kod deposu bulgusu
ikon: 🔎
ozet: kb x-repo ve x-commit değerlerini yalnız index.md'den okuyor; alt sistemin overview.md dosyasından okunacak tek bir çözümleme noktası render denetimini de stale'i de çok depolu bankaya açar.
---

**`kb` bir bankanın tek bir kod deposu olduğunu varsayıyor; bu varsayım yalnız `git.rs` içindeki iki fonksiyonda yaşıyor, ama `check` ve `stale` ona bankanın tamamı için tek bir cevap olarak bağlı.**

## Araştırma planı

---

**Tek alan var: küçük bir Cargo çalışma alanı. Sub-agent kullanılmadı; sentezi ve kitap atıflarını ana ajan yaptı.**

| Kaynak | Ne aranır? | Kim? |
|---|---|---|
| Kod ve testler (`crates/code`, `crates/cli`, `crates/markdown`, `crates/software-concerns`) | `x-repo`, `x-commit`, `x-branch` nerede okunuyor; `render` ve `stale` bunları nasıl kullanıyor; hangi testler davranışı sabitliyor | Ana ajan |
| `~/.local/share/knowledge-bank/` bankaları (`rpb`, `rustory`) | Gerçek bankaların alt sistem yapısı; `rpb`'nin değişmemesi gereken çıktısı | Ana ajan |
| `clean-software-concerns/rules.md` | `x-repo`, `x-commit`, `x-branch` kuralları (yalnız okundu, düzenlenmedi) | Ana ajan |
| Clean Code TR, Effective Rust | Planda anılacak kuralların sayfaları | Ana ajan |

Kod yüzeyi dar (`git.rs` 89, `check.rs` 45, `stale.rs` 52 satır, `main.rs`'te tek çağrı yeri); bölmenin getireceği bağlam kaybı kazancı aşar.

## Bulgular

---

**Gözlem kaynağıyla yazılır; çıkarım ayrıca belirtilir.**

- **Gözlem:** `x-repo` ve `x-commit` yalnız `index_field` ile `index` sayfasından okunuyor (`crates/code/src/git.rs:76`); `repository` (`git.rs:36`) ve `checked_commit` (`git.rs:41`) bunun ince sarmalayıcıları.
- **Gözlem:** Bu iki fonksiyonun çağıranı yalnız iki yer: `check` (`crates/code/src/check.rs:10`) ve `stale` eylemi (`crates/cli/src/main.rs:116-118`). `grep -rn "repository\|checked_commit" crates` başka çağıran göstermedi.
- **Gözlem:** `check` bankanın **bütün** sayfalarını (`log.md` ve `index.md` dahil) tek `tracked_files` listesine karşı denetliyor (`check.rs:28-42`); `warnings` saf fonksiyon, `Bank` ile dosya kümesi alıyor.
- **Gözlem:** `stale` saf fonksiyon; bütün düğümleri tek bir `changed: &[String]` listesine karşı geziyor (`crates/code/src/stale.rs:21-37`). Bağımlılar (`DependsOn`) grafikte doğrudan gelenlerden bulunuyor (`stale.rs:39-49`).
- **Gözlem:** Git'i çalıştıran tek yer `git.rs` (`git.rs:1` belge yorumu: "The only place that runs git"). `changed_since` yalnız commitlenmiş değişikliği sayıyor (`git.rs:49-57`).
- **Gözlem:** `GitError::NoRepository` ve `NoCommit` iletileri "the bank's index.md names no x-repo/x-commit" diyor (`git.rs:24-25`); CLI bunları `no_repository` ve `no_commit` kodlarına çeviriyor (`crates/cli/src/main.rs:51-52`). Bu kodları sınayan test yok (`grep` yalnız `main.rs`'i buldu).
- **Gözlem:** `x-branch` kodda yalnız `render` çıktısında gösteriliyor (`crates/software-concerns/src/notion.rs:99`, `index.md` için "Kaynak" çağrı kutusu); git komutlarına hiç girmiyor. `rules.md:18` de bunu "yalnız bilgi içindir" diye yazıyor.
- **Gözlem:** Alt sistem, `type: Subsystem` taşıyan `<klasör>/overview.md` sayfası (`rules.md:31`). Düğümün üstü `tree_parent` ile `overview`'a bağlanıyor (`crates/markdown/src/bank.rs:169`); `Page` ise `file` ve `front` taşıyor, id'si `BTreeMap` anahtarı (`bank.rs:15-28`).
- **Gözlem:** `rpb` bankasında yalnız `index.md` `x-repo`/`x-commit` taşıyor (`grep -rl '^x-repo\|^x-commit' --include=*.md` yalnız `index.md` verdi); alt sistemleri (`playback`, `record`, `versioning`) `type: Subsystem`, ama bu alanları taşımıyor.
- **Gözlem:** `rustory` bankasının `index.md` dosyasında bugün `x-repo` yok (`~/.local/share/knowledge-bank/rustory/index.md`); `bank-brief.md:33-34` alt sistem overview'ına `x-repo`, `x-branch`, `x-commit` yazılmasını ve yolların alt deponun köküne göre olmasını söylüyor.
- **Gözlem:** Mevcut testler: `crates/code/tests/{check,stale,git}.rs` ve `crates/cli/tests/stale.rs` index-only banka kullanıyor (`crates/code/tests/fixtures/station/index.md`); CLI testi gerçek git depoları kurup `index.md`'yi çalışma anında yazıyor (`crates/cli/tests/stale.rs:55-64`). Bu iki kalıp yeni testlere örnek.
- **Gözlem:** `rpb` taban çizgisi alındı: gerçek bankada `kb rpb stale` boş (x-commit = HEAD `1690544a`), bu yüzden tek başına zayıf kanıt. `x-commit` yirmi beş commit geriye alınmış bir kopyada 33 satır veriyor. Dosyalar: `side-session-notes/.../baseline.md` ve yanındaki `rpb-baseline-*` dosyaları.
- **Gözlem:** `kb rustory`, `rpb`, `principles`, `catalog` bankaları var; `kb` aracının kendi bir kaygı bankası yok. `kb <banka> stale`, `search` ve `dependents` bu iş için kullanılamadı.
- **Çıkarım:** Çözümleme (hangi sayfa hangi depoya bakar) tek bir fonksiyona taşınırsa `check` ve `stale` yalnız o fonksiyonu çağırır; `index.md` varsayılanı da orada kalır, `rpb` davranışı aynı kodun özel durumu olur.
- **Çıkarım:** `x-branch` hiçbir kararı etkilemediği için çözümleme koduna girmesi gerekmez; alt sistem overview'ında yazılması yeterli. Bunun tek görünür bedeli `render`'ın alt sistem sayfasında kaynak kutusu göstermemesi.
- **Gözlem:** `x-commit` tırnaksız sayı gibi yazılırsa (`x-commit: 1234567`) `as_str` boş döner ve `kb` "names no x-commit" der; tırnaklıysa git'e ulaşır (inceleme sırasında denendi). Mevcut `station` fixture'ında da tırnaksız bir değer var (`x-commit: 0000000`).
- **Gözlem:** `NodeId` `knowledge-core` içinde bir `String` takma adı; `knowledge-code` yalnız `knowledge-markdown` ve `regex`'e bağlı (`crates/code/Cargo.toml`) ve `knowledge_markdown` `NodeId`'yi yeniden dışa vermiyor. Anahtar türü `String` olmalı.
- **Gözlem:** `tree_parent` (`bank.rs:169`) eksik ara klasörde `None` döner (`tree_parent("c/leaf")`, `c/overview` yoksa); alt sistem yürüyüşü yukarı çıkmaya devam etmeli, iki kural farklı ve bu fark belgelenmeli. `OVERVIEW` sabiti `bank.rs`'te özel.
- **Gözlem:** `render` kaynak kutusunu yalnız tipsiz (`type` taşımayan) `index` sayfasında gösterir (`crates/software-concerns/src/notion.rs:92-99`); alt sistem overview'ı tipli olduğu için kutu görünmez.
- **Gözlem:** `crates/cli/src/launch.rs:54` belge yorumu `x-commit`'i bankaya bağlıyor; bu da değişen metinlerden biri.
- **Gözlem:** `kb`'nin `git diff ... <commit> HEAD --` çağrısı `commit` değerini doğrulamadan geçiriyor (`git.rs:54`); `-` ile başlayan değer seçenek sayılır. Bugün de böyle; alt sistem alanları yazan kişi sayısını artırır. Karar: ayrı küçük iş, D1 dışı.

## Mantık tutarlılığı

---

**Her iş kuralı tek yerde karar verilir; onu uygulayan her yer aynı şeyi söylüyor.**

| Kural | Karar veren | Uygulayan ya da tekrar eden | Tutarlı mı? |
|---|---|---|---|
| Bir sayfa hangi depoya ve commit'e göre okunur | Bugün `git.rs` `index_field` (`git.rs:76`). Sonra `source.rs::source_of`; tek yer | `check.rs:10` ve `main.rs:116-118` bugün aynı iki fonksiyonu çağırıyor | Evet, bugün tek karar yeri var. Değişiklikten sonra da tek yerde (`source.rs`) kalmalı; `check` ve `git.rs` kendi çözümlemesini yazmaz. [G5, s.289](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-289.js) |
| Bir sayfanın hangi klasör `overview`'larına bağlı olduğu | `bank.rs::tree_parent` (bir üst düğüm); sonra `Bank::enclosing_overviews` (bütün ata klasörler) | `source_of` yalnız `enclosing_overviews`'ı çağırır; `overview` adı `bank.rs`'teki tek sabitte | Bugün tek karar var. İki kural bilerek farklı: `tree_parent` eksik ara klasörde durur, yürüyüş geçer; fark belgelenir ve test eder. [G5, s.289](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-289.js), [G17, s.295](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-295.js) |
| `x-paths` ve test adı bir depoda var mı | `check.rs:28-42` | `stale.rs` aynı atıfı `references` ile okuyor (`references.rs:14`) | Evet; `references` iki tarafın ortak okuyucusu. |
| `x-repo` yalnız `index.md`'de | `rules.md:14,16` ve `git.rs:36` | `README.md:52`, `tools.rs:139`, `tools.rs:152`, `launch.rs:54`, `check.rs:8-9`, `GitError` iletileri (`git.rs:24-25`), `skills/kb/SKILL.md:20` | Değişiklikten sonra Hayır: bu yerler "bankanın `x-repo`'su" diyor. Y8 hepsini günceller; `rules.md` başka depoda, takip işi. [G11, s.292](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-292.js) |
| `x-repo` ile `x-commit` eşleşmesi (sınır) | `source.rs::source_of` | Yok | Yeni sınır, karar verildi: `x-repo` yazan alt sistemin `x-commit`'i index'ten gelmez; yoksa `no_commit` hatası. Tırnaksız sayı "yazılmamış" sayılır. [G3, s.289](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-289.js) |
| Hangi alanın "yazılmış" sayıldığı | `source.rs` `page_field` (boş metin ve metin olmayan değer yazılmamış) | Bugünkü `index_field` aynı süzgeci kullanıyor (`git.rs:81`) | Evet; süzgeç taşınır, değişmez. [G26, s.301](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-301.js) |

## Değişen türler

---

**Dokunulacak her tür tek bir iş yapar ve tek bir kaygıya hizmet eder.**

| Tür | 25 kelimelik tarif | Kaygı düğümü | Tek iş mi? |
|---|---|---|---|
| `CodeSource` (yeni; `source.rs`) | Bir sayfanın alıntıladığı kodun okunacağı depo yolunu, denetlendiği commit'i ve depoyu adlandıran sayfanın kimliğini taşıyan salt veridir. | Yok (kb'nin kaygı bankası yok) | Evet. Alanlar `pub`; yarım çifti (depo A, commit B) türün kendisi engellemez, tek fonksiyon (`source_of`) kurar ve testler kilitler. |
| `GitError` (`git.rs:15`) | Bir bankanın değişen dosyalarının neden listelenemediğini bildirir. | Yok | Evet, bilinçli kabul: `NoRepository` ve `NoCommit` bankada yazılı olmayan alanlardır, `Failed` git'in çalışmamasıdır; üçü de "değişen dosyalar listelenemedi" tek sonucunu anlatır ve CLI aynı `From` ile üç koda çevirir. Ayrı bir `SourceError` iki hata türü, iki `From` ve her çağıranda iki `?` getirirdi; bedeli kazancı aşar. `NoCommit` bir `repo_named_by` taşır. |

`Stale`, `Cause` ve `References` değişmez. `check` ve `stale` fonksiyonları `Bank`'ı ve çözümlemeyi tüketir; tür eklemez. Kaygı düğümü bulunamadı: `kb` için banka yok, bu yüzden bu işte "düğümü güncelle" adımı yok; kalıcı gerekçe `README.md` ve `tools.rs` açıklamalarına yazılır.

`git.rs` modül belgesi ("the only place that runs git") doğru kalır: `source.rs` bankanın alanlarını çözer, git'i çalıştırmaz; `git.rs` yalnız `changed_files_by_page` içinde `sources`'u (dolayısıyla `source_of`'u) çağırır. Bu yüzden `git.rs` ile `source.rs` ayrı modüller. [Tek sorumluluk, s.138](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-138.js), [uyum, s.140](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-140.js)

## Varsayımlar ve açık sorular

---

**Kararı değiştirebilecek bilinmeyenler burada durur; kullanıcı yanıtladıkları işaretli.**

- **Karar (kullanıcı):** `x-repo` yazan, `x-commit` yazmayan alt sistem hatadır (`no_commit`); index'in commit'i başka bir depoya ait olabilir, düşmek yanlış sonuç verirdi. Yalnız `x-commit` yazan alt sistem index'in deposuna karşı o commit'i kullanır.
- **Karar (kullanıcı):** Bayat düğüme dayanan düğümler, hangi alt sistemde olurlarsa olsunlar listelenir (`dependents` bunun için var). Kabul koşulu buna göre yazıldı: bayat düğümün kendisi yalnız değişen deponun düğümüdür.
- **Karar (kullanıcı):** `x-branch` yalnız bilgidir; `kb` okumaz, alt sistem sayfasında kaynak kutusu çıkmaz.
- **Karar (kullanıcı), takip:** `clean-software-concerns/rules.md` satır 14, 16–18, 113–114, D1 birleştikten sonra güncellenir. Bu oturum o depoyu düzenlemez.
- **Karar (kullanıcı), takip:** `-` ile başlayan `x-commit` değeri (`git diff` seçeneği sayılır) ayrı küçük iş; D1'e girmez.
- **Varsayım:** "Alt sistem" yalnız `type: Subsystem` taşıyan `<klasör>/overview.md`'dir. Bir sayfa kendi klasöründen köke doğru ilk bulunan alt sistemin alanlarına bağlıdır (`overview` sayfası da kendi alt sistemindedir); alt sistem olmayan `overview`'lar (`Area` vb.) atlanır; kök `overview` hiç sayılmaz. Alt sistem içinde başka alt sistem varsa en yakın olan geçerlidir ve hiçbir alan yazmamışsa yürüyüş durmaz, index'e iner (iç alt sistem dış alt sistemin alanlarını devralmaz). Alt sistem olmayan sayfalar (`log.md`, `index.md`, kök sayfalar) index'i kullanır.
- **Varsayım:** Alanlar tek tek çözülür: `x-repo` = alt sistemin ya da index'in; `x-commit` = alt sistemin ya da, alt sistem `x-repo` yazmamışsa, index'in. "Yazılmış" = boş olmayan metin; boş metin ya da metin olmayan değer (tırnaksız sayı) yazılmamış sayılır.
- **Varsayım:** `NoRepository` ve `NoCommit` bankadaki **bütün sayfalara** bakar (düğüm olmayanlar dahil), bugünkü bankaya bağlı davranışla aynı: index'te `x-repo`+`x-commit` olan ama tipli sayfası olmayan banka bugün boş yanıt verir, sonra da verir.
- **Kapsam dışı (kayıt):** Depo kimliği yol metnidir (`~/a` ile `/home/u/a/` iki depo sayılır: iki git çağrısı, iki uyarı); göreli `x-repo` `kb`'nin çalıştığı dizine göre çözülür (bugünkü davranış); yarım yapılandırılmış alt sistem (depo var, commit yok) bankanın bütün `stale`'ini durdurur ve bu README'de yazılır; kimlikler `/` ayracını kullanır (bugünkü Linux/macOS davranışı); `check`'in `okunamadı` uyarısı nedeni söylemez, `rpb` çıktısı değişmesin diye metin aynı kalır.

## Tasarım önerisi

---

**Tek bir `source_of(bank, id)` fonksiyonu sayfanın depo ve commit'ini çözer; `check` depoya göre gruplar, `stale` her (depo, commit) çiftini bir kez sorar, `index.md` varsayılan kalır.**

- **Seçilen:** `knowledge_markdown`'a `Bank::enclosing_overviews(id)` eklenir (sayfanın klasöründen köke, var olan `overview` sayfaları, en yakın önce). `knowledge_code`'a yeni `source.rs`: `CodeSource<'a> { repo, commit: Option<&'a str>, repo_named_by: &'a str }` (`Debug, PartialEq, Eq`; sıralı bir haritada anahtar olmadığı için `Ord` türetilmez), `sources(bank)` (kaynağı çözülen sayfalar, id sırasıyla; `check` ve `changed_files_by_page` ikisi de bunu kullanır) ve `source_of<'a>(bank: &'a Bank, id: &str) -> Option<CodeSource<'a>>`; `expand_home` ve alan okuyucu (`page_field`) oraya taşınır. `check`, `warnings_by_repository(bank, tracked)` ile sayfaları depoya göre gruplar. `git::changed_files_by_page(bank)` her (depo, commit) çiftini bir kez `changed_since` ile sorar ve sayfa kimliğini (`String`) paylaşılan dosya listesine (`Rc<[String]>`) eşler, hata sırasını iki aşamada sabitler (önce `NoRepository`/`NoCommit`, git'e dokunmadan); saf `stale(bank, changed)` bir arama kapanışı (`impl Fn(&str) -> &'c [String]`, yaşam süresi adlı) alır. `repository`, `checked_commit` ve bugünkü `index_field` silinir. Tek depolu banka tek gruba iner: çıktı, sıra ve hata koşulları bugünküyle aynı.
- **Seçilmeyen:** Her alt sistem için ayrı `Bank` okumak. Alt sistemler arası ilişkiler kaybolur, `bank.rs` büyük değişir.
- **Seçilmeyen:** `x-repo`'yu her sayfanın kendi front matter'ında istemek. Yüzlerce sayfada tekrar (G5) ve tutarsızlık riski.
- **Seçilmeyen:** `x-branch`'i çözümlemeye katmak. Hiçbir karar onu kullanmaz.
- **Seçilmeyen:** Ayrı `SourceError` türü ve `git.rs`'ten bankasız bir `Pin` girdisi. Daha temiz ayrım ama iki hata türü ve iki `From` getirirdi; `GitError` tarifi tek sonuç söylediği için kabul edildi.
- **Bedel:** `check::warnings` ve `stale::stale` imzaları değişir (testleri güncellenir); `GitError::NoCommit` bir `repo_named_by` taşır; yeni `escape_control` yardımcısı kimlik ve yolları iletilerde kontrol karakterlerinden arındırır (tırnaksız, bu yüzden bugünkü metinler aynı kalır); yeni modül `source.rs` ve yeni `Bank::enclosing_overviews`; README, `tools.rs`, `launch.rs`, `stale.rs`, `SKILL.md` metinleri güncellenir; hata iletileri değişir (hata kodları aynı kalır). `rpb` kilidi, alt sistem overview'ında kaynak alanı olmayan bankalar için geçerlidir; olanlar için çıktı bilerek değişir. Dosya sahipliği tek küme olduğu için iş sıralıdır.
