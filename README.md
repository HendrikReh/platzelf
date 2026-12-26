# Platzelf

An offline football management game for Apple Silicon Macs, built with Rust, Bevy and Blender. Take SV Eichenau through two amateur divisions or manage a top-flight club in Europe. Change the press at half-time, compare your team’s positions on the heatmap and plan training from the match report. The game is single-player and the interface is in German.

[Website and match replay](https://hendrikreh.github.io/platzelf/) · [Illustrated user guide](https://hendrikreh.github.io/platzelf/help.html) · [Build on macOS](#build-and-verification) · [First match](#first-match) · [Players](#player-profiles) · [Training](#from-match-to-training) · [Heatmaps](#reading-the-heatmap) · [Model calibration](docs/calibration.md)

[![SV Eichenau lined up in a 4-4-2 before kick-off, with tactics and substitutes on the right](docs/web/spieltag.webp)](docs/spieltag.png)

*Select any screenshot to open the full-size image.*

## Start menu

[![Platzelf start screen with the active lineup](docs/web/start.webp)](docs/start.png)

Choose **Spiel starten** or **Fortsetzen** to open the current career. **Karriere auswählen** lists the amateur and professional saves. Press **Esc** or click the Platzelf icon at the top left to pause, save and return to the menu. **Enter** opens the current career. **Beenden** and the window close button show the score, clock and save status before you quit.

**Über Platzelf** shows the version, copyright, operating system, CPU architecture, active graphics device and renderer, resolution and scale. **Einstellungen** applies the following preferences across careers.

- **Ton** controls locally synthesised whistle and goal effects. **Stadionpublikum** adds a loop while play is running, with volume based on attendance. Click the volume bar or use the plus and minus buttons. **Ton testen** enables sound and plays the whistle. System audio settings stay unchanged.
- Choose **Fenster** or **Vollbild**. The six display presets range from 14 to 38 inches. The plus and minus buttons select any whole inch between them. The diagonal is a manual sizing preference. The game limits the window to the monitor’s available logical dimensions and follows macOS display scaling. Full screen fills the current monitor regardless of preset.

[![Sound and display controls](docs/web/settings.webp)](docs/settings.png)

## Top-flight careers and Europe

In **Karriere**, select Germany, England, Spain, Italy, France or Portugal. Click any club to start or resume its own save. The green stripe marks initial Champions League entrants. These are fictional clubs. The German professional career and the Heide amateur career are separate worlds even when the names match.

[![Professional career selector](docs/web/career.webp)](docs/career.png)

- Each of six national first divisions plays a home and away schedule with 18 clubs. Each top six qualifies for the next season. The national calendar and six equal allocations are game rules. There are no professional lower divisions, qualifying rounds, registration lists or domestic cups.
- **Liga → Champions L.** shows the 36-club league phase, matches and knockout results. Each entrant plays eight distinct opponents from other countries, four home and four away. The top eight advance to the last 16. Positions 9–24 contest two-legged play-offs. Subsequent ties use aggregate scores until the single final. Ties go straight to simulated penalties with the players remaining on the pitch. The table uses points, goal difference, goals scored and then entry order. The schedule and seeding are simplified. See the [UEFA competition format](https://www.uefa.com/uefachampionsleague/news/02a8-216eb10b789e-0768c05cf31b-1000--champions-league-europa-league-and-conference-league-league/).
- European matches appear automatically after selected domestic rounds. Three days separate the league game from midweek, then four until the next league game. Nonparticipants get seven days. The rest of Europe continues if your club is eliminated. Cards and suspensions are tracked separately, using the same simplified sanction rules. The league scoring chart excludes European goals.
- Professional clubs have 25 players including three keepers. Use the bench page selector or **Kader** to rotate. Automatic selection weighs tiredness more heavily. European away travel adds residual fatigue. Professional match income and costs are simplified. **Verein** shows the current competition and turnaround.

[![First European matchday](docs/web/europe.webp)](docs/europe.png)

## First match

[Build the app](#build-and-verification) and open **dist/Platzelf.app**. The bundle script signs the app locally.

- **Spieltag** opens on your first fixture. Lime always means home and blue means away. The badge at the top right shows your club. Press **Anpfiff** or Space to start, pause or resume. Playback goes from 1× to 128×. Normal playback stops at half-time, a sending-off and full-time. **Bis Halbzeit** and **Bis Abpfiff** skip directly to the named break.
- **Taktik** shows the formation while paused. Click a player to inspect them. Drag one of your players onto another to swap positions. Drag a reserve onto a starter to make a substitution. Two clicks also work. After kickoff you have five changes. Use **Kader** to delegate changes or have the starting eleven picked for you before kickoff.
- **Laufwege** are tied to formation slots. Pause in **Taktik**, turn the heatmap off, click one of your outfield players, then click open grass. Up to three orange lines mark attacking targets. Click the player and **Laufweg löschen** to clear one. When the team attacks beyond 47 metres, off-ball players bias their movement toward the targets. Practising technique, transitions and passing builds familiarity. Technique gives an extra team practice point. Editing a target restarts practice.
- **Statistik** compares both teams. **Ticker** lists shots, goals, cards and substitution pairs. **Heatmap** displays position samples by team, player, half and possession. The transparency setting persists. With the overlay on, the field shows actual locations even when paused.
- **Kader** lists both squads, one at a time. Click column headings to sort. Select a player to see their ratings across the current formation. Movement costs fitness. A fifth yellow or second yellow in one match costs one fixture, a straight red costs two.
- **Liga** shows standings, scoring leaders and fixtures. In the amateur career all 12 matches in both leagues settle at full-time. **Nächster Spieltag** opens the next match. Two clubs move each way after 22 rounds. At the final whistle of round 22, select **Angebot** to accept a move, or leave it off to stay. **Saisonbilanz** shows your final standing, points, results, goals and qualification or promotion outcome. You can return to the match report or start the new season.
- **Verein** links to training and controls future home ticket prices, coaching, floodlights and borrowing. A fixture locks its price and attendance when it is created. A €5,000 loan costs €250 for each of the next 22 rounds, including any rounds in the next season.

### Season review

[![SV Eichenau’s season summary showing 11th place, 22 points and a record of six wins, four draws and twelve defeats](docs/web/season.webp)](docs/season.png)

*Choose **Zum Spielbericht** to revisit the final match or **Neue Saison starten** to begin the next season.*

## Player profiles

Open **Kader → Spielerprofile**, or select a player on the pitch and click **Profil**. Select either team. Click an attribute to rank the squad, then select a player on the left. The white mark on each bar is the squad average. The suggested drill below the bars follows the selected attribute.

[![Ole Hoff’s Basis profile with the squad ranked by dribbling, his physical measurements and the selected set-piece takers](docs/web/spielerprofil.webp)](docs/spielerprofil.png)

*Ole Hoff scores 84 with his left foot and 36 with his right. Select **Rechter Fuß** to compare his weaker foot with the rest of the squad.*

**Leistung** shows additional technical, physical, decision-making and goalkeeping attributes. **Belastung** shows match effort, maximum speed, high-speed distance, sprints, hard accelerations and braking, residual fatigue, attendance and simulated perceived effort. The two running thresholds of 19.8 and 25.2 km/h are inspired by [published Champions League tracking work](https://journals.muni.cz/studiasportiva/article/view/21146). Fast distance includes sprint distance. These are game indicators with one-second sampling.

[![Additional player attributes](docs/web/performance.webp)](docs/performance.png)

**Kader → Spielerprofile → Belastung** also estimates the current 20 m sprint time and 30–15 intermittent fitness test speed. The last training block shows total running distance, fast distance and session effort summed across both sessions in arbitrary units (sRPE). Amateur training uses 19.8 km/h and professional training uses above 19 km/h to match their different reference studies. The pro sprint block shows qualifying effort distance over five minutes. A dash means no corresponding data is available.

[![Player workload and training results](docs/web/load.webp)](docs/load.png)

Technical and physical skills use a scale of 1–99. Fitness is current condition in percent. Height and weight are in centimetres and kilograms. They stay fixed. All ratings and body measurements are generated for fictional players. A returning career receives stable profiles based on club, player number, position, preferred foot and previous skill.

| Attribute | Effect in this simulation | Training |
| --- | --- | --- |
| Dribbling, left foot, right foot | Close control under pressure, flank suitability and shot conversion | Technik and Schw. Fuß |
| Tackling | Winning the ball and avoiding fouls | Abwehr |
| Passing | Keeping the ball and selecting passing distances | Passspiel |
| Fitness | Current movement speed, positional rating and specialist selection | Erholung and rest between matches |
| Sprint and endurance | Top speed and sustained effort | Sprints and Ausdauer |
| Heading | Aerial contests and finishing corners | Abschluss |
| Free kicks and penalties | Specialist selection and conversion | Standards |
| Corners and throw-ins | Delivery quality and retaining possession | Standards |
| Height and weight | Reach and contact alongside jumping, strength and balance | Fixed |

Outfield actions use first touch, pressure, passing, crossing, body orientation approximated from pitch position, decision-making, anticipation and composure. The overview rating summarises suitability for a role. Open-play shots use finishing, foot and composure. Chance quality considers distance, angle, pressure and goalkeeper location. Goalkeepers use reflexes, handling and positioning to save, command for corners and distribution for passing choices.

**Spieltag → Statistik → Standards** compares free kicks, penalties, corners, throw-ins and headed shots. **Ticker** identifies the players involved. The game picks available outfield specialists by rating and current fitness. Restarts are resolved at the stoppage. There is no separate animation or manual taker assignment. Headed attempts currently come from corners. The physical effects are game-balancing assumptions.

## From match to training

Open **Training** directly or use **Spieltag → Statistik → Analyse & Training** at full time. Select a chart metric and click a fixture. The review shows your preparation for that fixture and compares its measures with the mean across up to five completed matches this season. Lime always represents your side on this chart, including away games. The match screen continues to use home and away colours.

[![Five-match expected goals chart, FC Auetal match report and weekly plan for transitions and passing](docs/web/training.webp)](docs/training.png)

*Eichenau lost 1–2 against Auetal despite creating 2.42 expected goals. The coach recommends **Umschalten** because only 35 of 246 receptions under pressure led to a forward pass across four comparable matches.*

The adviser looks at up to four of the last five reports with the same dominant attacking plan and competition type. One match is marked provisional. Low possession alone triggers no corrective drill. Pressure advice needs at least 20 pressured receptions. Finishing advice needs three comparable games, 30 shots and a substantial gap between expected and actual goals. These thresholds are design choices. For **Passspiel** and **Umschalten**, compare the proportion of losses and forward exits per pressured reception over several games.

- Accept the two suggestions or select drills manually. **Spezial** reveals sprint, strength, weaker foot, transition, goalkeeper and set-piece sessions. The team plan repeats until changed. Accepting advice also sets automatic groups, space, duration and intensity. Individual overrides remain active.
- **Gruppen** sets duration (30, 60 or 90 minutes), intensity and space. Small games favour touch and agility, larger ones give more sprint exposure. **Nach Belastung** adapts the chosen exercises for tired players, reserves and keepers. A personal focus replaces both sessions until you select **Auto**. Amateur players can miss sessions because of work. Floodlights reduce scheduling conflicts. Coaching improves learning in skill drills. Sprint and endurance work use their own dose response.
- Training runs once when you advance. The two dates are Tuesday and Thursday in a normal week. A short turnaround uses day one and the penultimate day. Exertion has a short-term cost and a slower recovery component. Gains depend on practice, current readiness and room to improve, with each skill capped at 99. The season break restores fitness.

[![Group settings and individual focus](docs/web/groups.webp)](docs/groups.png)

### Review a player’s progress

Open **Training → Verlauf** and use the arrows beside the player’s name. Compare pre-match fitness (lime) with minutes played (blue) over the last five fixtures. Check the minutes before comparing sprint counts across matches.

[![Lukas Winter’s fitness, minutes and actions across five games, with four days until the next fixture](docs/web/trend.webp)](docs/trend.png)

**Entwicklung** tracks twelve ability measures across up to 52 completed training blocks. Select an attribute to plot its trajectory. Changing employer starts a new history.

[![Lukas Winter’s development chart and changes in his ratings over four training blocks](docs/web/growth.webp)](docs/growth.png)

## Simulation limits

The [player model review](docs/player-model-review.md) records the pre-change design and research. The [calibration report](docs/calibration.md) explains how published amateur, Bundesliga and Champions League data inform running, training load, sprint and endurance development and recovery. It includes sources, error measurements and a reproducible test command. The game makes possession decisions at six-second intervals and samples movement once per second. Technical development and expected goals remain game estimates. The model has no clinical injury predictions, live tracking feed or independent validation on individual club records.

## Reading the heatmap

**Spieltag → Heatmap** opens the overlay immediately. **Positionen** keeps the original team, individual, half and possession filters. Adjust **Transparenz** to see more of the pitch or more of the map. A lower value makes the overlay stronger. **Filter zurücksetzen** returns to the managed team and all phases. The overlay can stay on while you watch the match.

Use the arrows below the heatmap tabs for sprint starts, turnovers, pressured receptions, pressing regains, shots and forward exits. A pressured reception has an opponent within five metres at pass arrival. An exit is a subsequent pass more than five metres forward. A pressing regain requires a nearby opponent and a direct turnover. The event filters include leading, level or trailing from the selected side’s perspective. Shot maps assign penalties and corner headers representative locations.

[![Pressured receptions in Europe](docs/web/events.webp)](docs/events.png)

**Taktikvergleich** follows your outfield players for position maps and the whole managed team for events. Event maps use occurrences per 90 minutes with raw sample counts alongside. Play for several minutes, change your formation, playing style, pressing or a run under **Taktik**, then continue. Return to **Heatmap → Taktikvergleich**. Several edits during one pause count as one change. Substitutions alone do not start a new interval. Use the arrows to browse successive changes.

- **Vorher** and **Nachher** show where the team spent its time using a shared colour scale. Each grid cell measures its share of total outfield player-seconds in that period. A longer period does not automatically produce a hotter map.
- **Differenz** shows where that share rose in orange and fell in blue. The markers show current positions. The colours describe movement across the selected intervals.
- **Im Angriffsdrittel** measures the share of outfield player time in the attacking third. **Ballbesitz** is the team's possession percentage. **xG für** and **xG gegen** are the simulation's expected goals created and conceded, scaled to 90 minutes. Short stretches can give extreme rates. Changes in score, opposing play, substitutions and dismissals also affect the comparison.

[![A half-time switch from 4-4-2 to 4-3-3 in a simulated test match](docs/web/taktikvergleich.webp)](docs/taktikvergleich.png)

The current match's tactical history is saved with the career. Old saves retain their position heatmaps. Their first recorded tactical interval starts when play resumes in this build. Advancing to the next fixture starts a new history.

## Saves

The default amateur save is `~/Library/Application Support/Platzelf/karriere.json`. Professional saves use `karriere.pro-<start-club-id>.json` beside it. Reopen them from **Karriere** using the original starting club. Changes save when paused and about every eight seconds during play. The start screen remembers the last career and opens it paused. Sound and display preferences live in `karriere.settings.json` beside the saves. A parse failure protects the original file and displays a warning. To play another career without touching the default, run `PLATZELF_SAVE="$HOME/platzelf-second.json" cargo run --release`.

## Build and verification

Install Rust, Cargo and Apple’s command-line tools on an Apple Silicon Mac. The rendered stadium is included. Blender is only needed to edit the ground.

```sh
git clone https://github.com/HendrikReh/platzelf.git
cd platzelf
./bundle.sh
open dist/Platzelf.app
```

To run directly from source and check the project, use

```sh
cargo run --locked --release
cargo test --locked --release -- --nocapture
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
```

The build used Rust 1.94.1, Bevy 0.17.3 and bevy_egui 0.38.1. The target-specific Cargo configuration tunes release code for the local processor. Rebuild on the intended Mac for machine-specific optimization. The package uses the system font where available, a single pre-rendered ground texture, lightweight overlays and reduced redraw rates while paused. The release executable was verified as arm64 and reported Metal on an Apple M2 Pro. No M4 benchmark was performed.

A window capture is available for smoke testing. Set `PLATZELF_PREVIEW` to an absolute PNG output path to capture the app once the stadium is loaded and then exit.

## Artwork

[ground.py](art/ground.py) generates the editable scene at `art/Heidepark.blend` and renders its 2440 × 1600 orthographic view. The generated Blender project stays local. Running the following command replaces both the scene and the exported PNG, so save manual scene edits separately.

```sh
/Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup --python-exit-code 1 --python art/ground.py
```
