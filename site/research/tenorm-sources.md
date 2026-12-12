# Tenorm · The test drive (internal sources)

## The judgment

[German Federal Court of Justice (BGH), 18 September 2020, V ZR 8/19](https://www.bundesgerichtshof.de/SharedDocs/Entscheidungen/DE/Zivilsenate/V_ZS/2019/V_ZR___8-19.pdf?__blob=publicationFile) · ECLI:DE:BGH:2020:180920UVZR8.19.0

A supposed customer never returned from a one-hour solo test drive. A woman later paid €46,500 for the car after seeing registration certificates, Parts I and II, forged on stolen official forms. Registration failed because the car had been reported stolen (¶¶1–2).

- **The dealer voluntarily gave up direct possession** despite the deception. The driver controlled the car on public roads without supervision and lacked the relationship of dependence required by [§ 855 BGB](https://www.gesetze-im-internet.de/bgb/__855.html). Non-return therefore did not trigger the bar for involuntary loss under [§ 935(1), sentence 1](https://www.gesetze-im-internet.de/bgb/__935.html). There is no one-hour cutoff (¶¶9–14, 21–26).
- **The buyer acquired ownership** through agreement and delivery ([§ 929, sentence 1](https://www.gesetze-im-internet.de/bgb/__929.html)) despite the seller’s lack of title. Under [§ 932(1), sentence 1 and (2)](https://www.gesetze-im-internet.de/bgb/__932.html), knowing this or missing it through gross negligence defeats good faith. Checking Part II is ordinarily a minimum safeguard. The BGH accepted that she could not detect the forgery and no warning signs required further inquiry (¶¶27–30).
- **The dealer’s [§ 985](https://www.gesetze-im-internet.de/bgb/__985.html) claim for the car failed.** The buyer could demand both originals ([§ 952](https://www.gesetze-im-internet.de/bgb/__952.html) by analogy). The spare key was a separate accessory never delivered to her, so her key claim failed. Her appeal seeking a separate declaration of title was inadmissible (¶¶7, 32–34).

## The model

- `src/Cases/de/zivilrecht/bgh-vzr8-19-probefahrt/f1_probefahrt.lf` (3–46) supplies initial ownership and possession, deception, the solo hour, non-return, later transfer agreement, delivery, lack of actual knowledge and presentation of Part II. Transaction dates are illustrative. Assessing the forgery and warning signs takes human judgment.
- `src/Law/De/Rechtsprechung/BGH/V_ZR/2019/V_ZR_8_19.lf` (111–159, 183–197) links rules to paragraphs. A read-only run of the queries in `src/Cases/de/zivilrecht/bgh-vzr8-19-probefahrt/f1_probefahrt.yaml` (15–38) supported good faith, buyer ownership and only the papers claim. Appeal procedure is outside the model.
- **Variant v2** supposes only Part I was shown. Removing the Part II fact made the evaluator infer gross negligence and support the dealer’s car claim alone. The possession analysis stayed the same. Both changed claims are marked `known_gaps` because the model gives one answer where the specification records competing views. The 2020 court never decided this hypothetical. See `sources/cases/de/zivilrecht/bgh-vzr8-19-probefahrt/erwartung.yaml` (280–337).

## A possible workflow

“The file is silent” differs from “the buyer never saw Part II.” [BGH, 23 September 2022, V ZR 148/21, ¶¶16–26](https://www.bundesgerichtshof.de/SharedDocs/Entscheidungen/DE/Zivilsenate/V_ZS/2021/V_ZR_148-21.pdf?__blob=publicationFile) places proof of non-presentation on the party challenging good faith. The buyer generally must detail when, where and how Part II was shown and checked. A lawyer could record that account, assess warning signs and revisit the car and papers claims without reopening the earlier possession question.
