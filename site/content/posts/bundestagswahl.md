> TLDR 5k Wahlstimmen Diskrepanzen vermutlich durch menschliche Fehler, die aber keinen Einfluss auf das Wahlergebnis, die Sitzverteilung oder die 5% Hürde haben und beim endgültigen Ergebnis korrigiert werden.

Ich bin zunächst auf das Thema aufmerksam geworden durch einen Post der Diskrepanzen gezeigt hat zwischen den Bundestagswahl Stimmen die in Aschaffenburg ausgezählt wurden und den Stimmen die von der Bundeswahlleiterin vorläufig veröffentlicht wurden.

<div class="source-grid"><figure><a href="https://wahl.aschaffenburg.de/bundestagswahl2025/ergebnisse.html"><img loading="lazy" src="/media/election/aschaffenburg_kreiswahlleiter.png" alt="Stadt Aschaffenburg"></a><figcaption><a href="https://wahl.aschaffenburg.de/bundestagswahl2025/ergebnisse.html">Stadt Aschaffenburg</a></figcaption></figure><figure><a href="https://bundeswahlleiterin.de/bundestagswahlen/2025/ergebnisse/bund-99/land-9/wahlkreis-246.html"><img loading="lazy" src="/media/election/aschaffenburg_bundeswahlleiterin.png" alt="Bundeswahlleiterin Aschaffenburg"></a><figcaption><a href="https://bundeswahlleiterin.de/bundestagswahlen/2025/ergebnisse/bund-99/land-9/wahlkreis-246.html">Bundeswahlleiterin Aschaffenburg</a></figcaption></figure></div>

Dabei sieht man, dass auf der Seite der Bundeswahlleiterin die CDU, SPD, FDP, AfD, Tierschutzpartei, BP 1 Stimme weniger, die Linke, die Partei 2 Stimmen weniger, Bündnis Deutschland 22 Stimmen weniger und das BSW 23 Stimmen weniger haben als auf Seite der Stadt Aschaffenburg.

Das hat mich irritiert und ich habe mir ein paar Wahlkreise angeschaut und festgestellt, dass es weitere Wahlkreisen gibt, die kleine Diskrepanzen haben.

<figure class="constituencies"><img loading="lazy" src="/media/election/wahlkreise.svg" alt="Die 299 Wahlkreise in Deutschland"></figure>

Damit ich die Daten aller 299 Wahlkreise nicht händisch überprüfen musste, wollte ich den Vergleich automatisieren.

Dafür benötigte ich jedoch zunächst die Originaldaten.
Um diese zu finden, musste ich für jeden Wahlkreis zunächst auf Wikipedia die zuständige Wahlkreisleitung ermitteln und anschließend auf der Website der jeweiligen Gemeinde nach den originalen Auszählungsdaten suchen.

## Wahlsoftware Anbieter

Dabei fielen mir unterschiedliche Datenaufmachungen auf, die von mehreren Wahlkreisen verwendet wurden:

<div class="source-grid"><figure><a href="https://www.votegroup.de/"><img loading="lazy" src="/media/election/votegroup.png" alt="Wahlabwicklungssystem (WAS)"></a><figcaption><a href="https://www.votegroup.de/">Wahlabwicklungssystem (WAS)</a> wird verwendet von etwa 30% der Wahlkreise in Deutschland (Bayern, Saarland, Berlin, Brandenburg, Hamburg, Schleswig Holstein, Bremen und vereinzelte Wahlkreise in anderen Bundesländern).</figcaption></figure><figure><a href="https://wahlen.votemanager.de/"><img loading="lazy" src="/media/election/votemanager.png" alt="VoteManager"></a><figcaption><a href="https://wahlen.votemanager.de/">VoteManager</a> wird verwendet von etwa 30% der Wahlkreise (Niedersachsen, Nordrhein-Westfalen, Hessen, Baden-Württemberg, Sachsen Anhalt) und war sehr einfach zu verarbeiten, weil sie eine JSON API zur Verfügung stellen.</figcaption></figure><figure><a href="https://wahlen.mvnet.de/wahl/bund"><img loading="lazy" src="/media/election/mvnet.png" alt="MVNet"></a><figcaption><a href="https://wahlen.mvnet.de/wahl/bund">MVNet</a> wird ausschließlich verwendet von Mecklenburg-Vorpommern und war schwierig zu analysieren, da keine ordentliche HTML Struktur vorhanden war und alle Elemente absolut positioniert waren.</figcaption></figure><figure><a href="https://wahl.krzn.de/bw2025/"><img loading="lazy" src="/media/election/krzn.png" alt="Krzn"></a><figcaption><a href="https://wahl.krzn.de/bw2025/">Krzn</a> wird verwendet von einzelnen Wahlkreisen in Nordrhein-Westfalen und bot eine CSV Datei zum Download an.</figcaption></figure><figure><a href="https://wahlen.thueringen.de/datenbank/wahl1/wahl.asp?wahlart=BW&wJahr=2025&zeigeErg=SORTWK"><img loading="lazy" src="/media/election/thueringen.png" alt="Wahlen Thüringen"></a><figcaption><a href="https://wahlen.thueringen.de/datenbank/wahl1/wahl.asp?wahlart=BW&wJahr=2025&zeigeErg=SORTWK">Wahlen Thüringen</a></figcaption></figure><figure><a href="https://www.wahlen.sachsen.de/bundestagswahlen-2025-wahlergebnisse.php"><img loading="lazy" src="/media/election/sachsen.png" alt="Wahlen Sachsen"></a><figcaption><a href="https://www.wahlen.sachsen.de/bundestagswahlen-2025-wahlergebnisse.php">Wahlen Sachsen</a></figcaption></figure></div>

Nachdem ich mühselig alle 299 [Quellen](https://github.com/SamuelScheit/bundestagswahl2025/blob/a003cd02b6c40370187beee9e275497522ec86cc/wahlbezirke/wahlbezirke.ts) der Wahlkreise zusammengesucht habe, habe ich für jeden Wahlanbieter ein [Skript geschrieben](https://github.com/SamuelScheit/bundestagswahl2025/blob/a003cd02b6c40370187beee9e275497522ec86cc/wahlbezirke/scrape.ts), dass die Daten herunterlädt und in ein einheitliches Format bringt. [(Hier zu finden)](https://github.com/SamuelScheit/bundestagswahl2025/blob/a003cd02b6c40370187beee9e275497522ec86cc/wahlbezirke/data/out.json)

## Datenanalyse

Jetzt zum spannenden Teil, der Datenanalyse. Nachdem ich nun beide Datenquellen (Bundeswahlleiterin und Wahlkreise) in einem einheitlichen Format hatte, konnte ich die Wahlkreisergebnisse der Bundeswahlleiterin mit den original Daten der Wahlkreise vergleichen und die Differenz der Stimmen berechnen.

<!-- demo:election -->

Um die gesamt Menge an Stimmen besser visualisieren zu können, habe ich die Differenzen pro Partei zusammengefasst.

<!-- demo:totals -->

Dabei sieht man, dass das BSW die höchste Diskrepanzen hat, gefolgt von der CDU und dem Bündnis Deutschland. Besonders ist dabei, dass das BSW und Bündnis Deutschland im Vergleich zu ihrer Gesamtstimmenanzahl die höchste relative Diskrepanz haben.

Jedoch ist die absolute Diskrepanz zu den 49.927.315 abgegebenen Stimmen mit 0,04% gering und hat keinen Einfluss auf das Wahlergebnis und keinen Einfluss auf die Sitzverteilung und auch keinen Einfluss auf die 5% Hürde für den Einzug in den Bundestag.

## Ursachen für Diskrepanzen

ChatGPT zeigt folgende mögliche Ursachen für die Diskrepanzen:

1. **Übertragungs- und Meldefehler**
    - **Manuelle Eingabefehler**: In vielen Gemeinden werden die Ergebnisse zunächst per Hand in ein System eingegeben oder telefonisch übermittelt. Hier können Tippfehler und Verwechslungen auftreten.
    - **Fehlende oder falsche Meldungen**: Falls ein Wahlkreis seine Ergebnisse verspätet oder fehlerhaft meldet, kann es zu Abweichungen kommen.

2. **Unterschiede zwischen vorläufigen und endgültigen Ergebnissen**
    - **Korrekturen nach erneuter Prüfung**: Nach der ersten Erfassung werden die Wahlergebnisse von den Wahlleitern geprüft, was zu Anpassungen führen kann.
    - **Fehlende Berücksichtigung von Nachmeldungen**: Manche verspäteten Meldungen werden erst im endgültigen Wahlergebnis berücksichtigt.

Solche menschlichen Fehler sind erwartbar bei einer Wahl mit 299 Wahlkreisen, ~675.000 Wahlhelfern und 49.927.315 abgegebenen Stimmen. Erfreulicherweise sind die Diskrepanzen sehr gering und haben keinen relevanten Einfluss auf das Wahlergebnis.

Zudem wurde bei der Bundeswahlleiterin nur das vorläufige Ergebnis veröffentlicht. Das endgültige Ergebnis wird erst nach der Prüfung der Wahlkreise veröffentlicht, bei der etwaige Fehler noch korrigiert werden.

Die [Bundeswahlleiterin](https://www.bundeswahlleiterin.de/bundestagswahlen/2025/fakten-desinformation.html#35f7a3f4-df1d-4446-a98e-bd4179d381bf) schreibt dazu folgendes:

<figure><img loading="lazy" src="/media/election/bundeswahlleiterin.png" alt="Vorläufige Ergebnisse der Bundeswahlleiterin"><figcaption>Vorläufige Ergebnisse der Bundeswahlleiterin</figcaption></figure>

[Alle Skripte und archivierten Daten auf GitHub](https://github.com/SamuelScheit/bundestagswahl2025)

## Ausblick

In Zukunft könnte der Vergleich auch noch auf Direktmandate ausgeweitet werden.

Ich habe hier drauf verzichtet, weil kleine Fehler beim Direktmandat keine Auswirkungen haben, da nur der Kandidat in den Bundestag einzieht, der die meisten Stimmen in seinem Wahlkreis hat. Außerdem würden grobe Fehler dem Direktkandidaten sofort auffallen.

Wenn man die Auswertung noch weiter in der Tiefe betreiben möchte, dann könnte man nicht nur die Bundeswahlleiter Ergebnisse überprüfen, sondern auch die Kreiswahlergebnisse. Indem man die Stimmen aus den einzelnen Gemeinden aggregiert und vergleicht.

Das Problem dabei ist, dass einige Gemeinden die Ergebnisse nicht online zur Verfügung stellen oder in einem eigenen Format veröffentlichen, dass die Automatisierung erschwert.

## Update

Mithilfe der gesammelten Daten habe ich eine interaktive Wahlkarte erstellt, die die Ergebnisse für jede Gemeinde zeigt: \
[bundestagswahl.samuelscheit.com](https://bundestagswahl.samuelscheit.com/)

<figure><a href="https://bundestagswahl.samuelscheit.com/"><img loading="lazy" src="/media/election/map.png" alt="Interaktive Wahlkarte"></a><figcaption><a href="https://bundestagswahl.samuelscheit.com/">Interaktive Wahlkarte</a></figcaption></figure>
