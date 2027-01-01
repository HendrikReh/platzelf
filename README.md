# Platzelf

An offline football manager for Apple Silicon Macs, built with Rust, Bevy and Blender. Take a village club from the Kreisliga to the Champions League, or start anywhere in six German divisions and five other countries. Every match is simulated and can be watched. Players grow up, age and retire, rivals follow you for decades, and your career ends when you decide. The game is single-player and comes in English and German.

[Website and match replay](https://hendrikreh.github.io/platzelf/) · [Illustrated user guide](https://hendrikreh.github.io/platzelf/help.html) · [Download](#download) · [Build on macOS](#build-and-verification) · [Career](#career) · [Matchday](#matchday) · [Club](#club) · [Players](#players) · [Training](#from-match-to-training) · [Heatmaps](#reading-the-heatmap) · [Model calibration](docs/calibration.md)

[![SV Rheinhagen in a 3-5-2 before a league match, with tactics and substitutes on the right](docs/web/match.webp)](docs/match.png)

*Select any screenshot to open the full-size image.*

## Download

**[Download Platzelf 0.2.0 for Mac](https://github.com/HendrikReh/platzelf/releases/download/v0.2.0/Platzelf-v0.2.0-macOS-arm64.zip)** (ZIP, 37 MB). It runs on Macs with Apple silicon, from the M1 on. The [release notes](https://github.com/HendrikReh/platzelf/releases/tag/v0.2.0) contain the checksum.

Apple has not notarized the app, so macOS blocks the first launch.

1. Extract the ZIP file and move **Platzelf** to Applications.
2. Open it once and close the message from macOS.
3. Open **System Settings → Privacy & Security**, scroll down and choose **Open Anyway**.

## Career

[![New career page with divisions, clubs, difficulty, challenge and world code](docs/web/new.webp)](docs/new.png)

- **The world** has 90 German clubs in six connected divisions, from the Kreisliga to the 1. Liga, and first divisions in England, Spain, Italy, France and Portugal. Two clubs move up and two move down between neighbouring German divisions. Clubs, strengths and players are generated for every career. The same world code creates the same world.
- **The week** starts with at most three decisions: contracts, unhappy players, job offers, board matters or one of 76 stories. Your assistant carefully settles whatever you leave open.
- **The German Cup** has seven rounds with all 90 clubs. The smaller club plays at home, and a draw goes straight to penalties.
- **The Champions League** has a 36-club league phase with eight matches per club. The top eight advance to the last 16, and positions 9–24 contest two-legged play-offs. The top six of each first division qualify. The equal allocation and the schedule are simplified. See the [UEFA competition format](https://www.uefa.com/uefachampionsleague/news/02a8-216eb10b789e-0768c05cf31b-1000--champions-league-europa-league-and-conference-league-league/).
- **Difficulty** changes money, the board’s patience and how well rivals recruit. It does not change the matches.

In test careers run by a simple automatic manager, the climb from the Kreisliga to the 1. Liga took between 10 and 23 seasons.

[![The week page with three cards, club figures, the next opponent and the latest news](docs/web/week.webp)](docs/week.png)

### Legacy

**Club → History** keeps every season, all champions, your records, great matches and former players. Some of them return as coaches or scouts. Six optional challenges add goals with their own rules. **Career → Look back and retire** turns the career into a legacy score and a place in the hall of fame.

[![Seventeen seasons at SV Rheinhagen and the champions of 2049/50](docs/web/seasons.webp)](docs/seasons.png)

[![Career review with titles, clubs, companions and a legacy of 799 points](docs/web/farewell.webp)](docs/farewell.png)

## Matchday

[Download the app](#download) or [build it yourself](#build-and-verification).

- Lime always means home and blue means away. The badge at the top right shows your club. Press **Kick off** or Space to start, pause or resume. Playback goes from 1× to 128×. **To half-time** and **To full time** skip ahead.
- **Tactics** shows the formation while paused. Drag one of your players onto another to swap positions, or drag a reserve onto a starter to make a substitution. Two clicks also work. After kick-off you have five changes. Use **Squad** to delegate changes or have the starting eleven picked for you.
- Every formation, style and pressing level has a counter. The panel shows whether yours is favourable. Opponents study you and adapt if you always play the same way.
- **Runs** are tied to formation slots. Pause, turn the heatmap off, click one of your outfield players, then click open grass. Up to three orange lines mark attacking targets. Technique, transitions and passing drills build familiarity.
- **Stats** compares both teams, including set pieces. **Events** lists shots, goals, cards and substitutions. Restarts are resolved at the stoppage without a separate animation.
- A fifth yellow card or a second yellow in one match costs one fixture, a straight red costs two. Domestic and European cards are counted separately.
- **League** shows the tables, scorers and fixtures of every division, the cup and the Champions League.

[![SV Eichenau’s season review with 10th place, 22 points and a missed target](docs/web/season.webp)](docs/season.png)

## Club

- **Board:** agree a season target. A bold one brings a bigger wage budget and less patience. A sacking always follows a warning with a points target. Afterwards, other clubs make you an offer.
- **Grounds:** develop the stadium, academy, training ground, medical care and scouting in four steps each. The largest stadium holds 62,000. Every level has running costs.
- **Finances:** set the ticket price, compare an ordinary week’s income with its costs and take out a loan. Lasting debt leads to a transfer ban and a points deduction.
- **Rivals:** four coaches with their own styles cross your path. They age, change clubs and try to sign your players.

[![The club grounds with stadium, academy, training ground, medical centre and scouting office](docs/web/campus.webp)](docs/campus.png)

[![Four rival coaches with portraits, styles, results and the intensity of each rivalry](docs/web/rivals.webp)](docs/rivals.png)

## Players

Open **Squad → Transfers** during the summer or winter window. Every candidate has a main motive, such as money, match time or living nearby. Negotiate wage, contract length, role and, for professionals, a fee. Potential is only an estimate. It becomes more precise with training, match time and better scouting.

[![Transfer candidates with a negotiation open on the right](docs/web/market.webp)](docs/market.png)

**Squad → Player profiles** compares both teams. Click an attribute to rank the squad, then select a player on the left. The white mark on each bar is the squad average. The suggested drill below the bars follows the selected attribute. **Person** shows age, character, contract and career.

[![Malik Horn’s profile with the squad ranked by dribbling, physical measurements and the selected set-piece takers](docs/web/profile.webp)](docs/profile.png)

**Performance** shows additional technical, physical, decision-making and goalkeeping attributes.

[![Additional player attributes](docs/web/performance.webp)](docs/performance.png)

**Workload** shows match effort, maximum speed, high-speed distance, sprints, hard accelerations and braking, residual fatigue and training load in arbitrary units (sRPE). The two running thresholds of 19.8 and 25.2 km/h are inspired by [published Champions League tracking work](https://journals.muni.cz/studiasportiva/article/view/21146). Fast distance includes sprint distance. A dash means that no comparable data is available. These are game indicators with one-second sampling.

[![Player workload and training results](docs/web/load.webp)](docs/load.png)

Technical and physical skills use a scale of 1–99. All ratings, faces and body measurements are generated for fictional players.

| Attribute | Effect in this simulation | Training |
| --- | --- | --- |
| Dribbling, left foot, right foot | Close control under pressure, flank suitability and shot conversion | Technique and Weaker foot |
| Tackling | Winning the ball and avoiding fouls | Defending |
| Passing | Keeping the ball and selecting passing distances | Passing |
| Fitness | Current movement speed, positional rating and injury risk | Recovery and rest between matches |
| Sprint and endurance | Top speed and sustained effort | Sprints and Endurance |
| Heading | Aerial contests and finishing corners | Finishing |
| Free kicks and penalties | Specialist selection and conversion | Set pieces |
| Corners and throw-ins | Delivery quality and retaining possession | Set pieces |
| Height and weight | Reach and contact alongside jumping, strength and balance | Fixed |

Outfield actions use first touch, pressure, passing, crossing, body orientation approximated from pitch position, decision-making, anticipation and composure. Chance quality considers distance, angle, pressure and goalkeeper location. Goalkeepers use reflexes, handling and positioning to save, command for corners and distribution for passing choices. The physical effects are game-balancing assumptions.

## From match to training

Your assistant plans the training until you choose **Plan it myself** on the week page. Open **Training** directly or use **Matchday → Stats → Analysis & training** at full time. Select a chart metric and click a fixture. The review compares its measures with the mean across up to five completed matches this season. Lime always represents your side on this chart, including away games.

[![Five-match expected goals chart, match report against TuS Elben and a weekly plan for transitions and passing](docs/web/training.webp)](docs/training.png)

*Eichenau lost 0–2 at Elben with 0.44 expected goals. The coach recommends **Transitions** because only 22 of 217 receptions under pressure led to a forward pass across four comparable matches.*

The adviser looks at up to four of the last five reports with the same dominant attacking plan and competition type. Low possession alone triggers no corrective drill. Pressure advice needs at least 20 pressured receptions. Finishing advice needs three comparable games, 30 shots and a substantial gap between expected and actual goals. These thresholds are design choices.

- Accept the two suggestions or select drills manually. **Special** reveals sprint, strength, weaker foot, transition, goalkeeper and set-piece sessions. The team plan repeats until changed.
- **Groups** sets duration (30, 60 or 90 minutes), intensity and space. **By workload** adapts the chosen exercises for tired players, reserves and keepers. A personal focus replaces both sessions until you select **Auto**. Amateur players can miss sessions because of work.
- Training runs once when you advance. Exertion has a short-term cost and a slower recovery component. Gains depend on practice, age, current readiness and room to improve.

[![Group settings and individual focus](docs/web/groups.webp)](docs/groups.png)

**Training → Form** compares pre-match fitness (lime) with minutes played (blue) over the last five fixtures.

[![Simon Kroll’s fitness, minutes and actions across five games](docs/web/trend.webp)](docs/trend.png)

**Development** tracks twelve ability measures across up to 52 completed training blocks.

[![Simon Kroll’s development chart and changes in his ratings over four training blocks](docs/web/growth.webp)](docs/growth.png)

## Simulation limits

The [player model review](docs/player-model-review.md) records the research behind the first version. The [calibration report](docs/calibration.md) explains how published amateur, Bundesliga and Champions League data inform running, training load, sprint and endurance development and recovery. It includes sources, error measurements and a reproducible test command. The game makes possession decisions at six-second intervals and samples movement once per second. Technical development and expected goals remain game estimates. The model has no clinical injury predictions, live tracking feed or independent validation on individual club records.

## Reading the heatmap

**Matchday → Heatmap** opens the overlay immediately. **Positions** keeps the original team, individual, half and possession filters. Adjust **Transparency** to see more of the pitch or more of the map. A lower value makes the overlay stronger. **Reset filters** returns to the managed team and all phases. The overlay can stay on while you watch the match.

Use the arrows below the heatmap tabs for sprint starts, turnovers, pressured receptions, pressing regains, shots and forward exits. A pressured reception has an opponent within five metres at pass arrival. An exit is a subsequent pass more than five metres forward. A pressing regain requires a nearby opponent and a direct turnover. The event filters include leading, level or trailing from the selected side’s perspective. Shot maps assign penalties and corner headers representative locations.

[![Pressured receptions during a 4–1 away win](docs/web/events.webp)](docs/events.png)

**Compare tactics** follows your outfield players for position maps and the whole managed team for events. Event maps use occurrences per 90 minutes with raw sample counts alongside. Play for several minutes, change your formation, playing style, pressing or a run under **Tactics**, then continue. Return to **Heatmap → Compare tactics**. Several edits during one pause count as one change. Substitutions alone do not start a new interval. Use the arrows to browse successive changes.

- **Before** and **After** show where the team spent its time using a shared colour scale. Each grid cell measures its share of total outfield player-seconds in that period. A longer period does not automatically produce a hotter map.
- **Difference** shows where that share rose in orange and fell in blue. The markers show current positions. The colours describe movement across the selected intervals.
- **In the final third** measures the share of outfield player time in the attacking third. **Possession** is the team's possession percentage. **xG for** and **xG against** are the simulation's expected goals created and conceded, scaled to 90 minutes. Short stretches can give extreme rates. Changes in score, opposing play, substitutions and dismissals also affect the comparison.

[![A half-time switch from 4-4-2 to 4-3-3 in a simulated test match](docs/web/comparison.webp)](docs/comparison.png)

The current match's tactical history is saved with the career. Advancing to the next fixture starts a new history.

## Menu and settings

[![Platzelf start screen with the active line-up](docs/web/start.webp)](docs/start.png)

**Continue** opens the current career. Press **Esc** or click the Platzelf icon at the top left to pause, save and return to the menu. **Settings** applies to all careers.

- **Language** follows macOS or is fixed to English or German. Names of clubs and leagues stay German.
- **Sound** controls locally synthesised whistle and goal effects, **Stadium crowd** a loop with volume based on attendance.
- **Display** offers a window or full screen. Six presets and single-inch steps cover 14 to 38 inches. The window never exceeds the available space.
- **Explanations** switches the assistant’s hints during the first season on or off.

[![Sound, display and language controls](docs/web/settings.webp)](docs/settings.png)

## Saves

Careers live in `~/Library/Application Support/Platzelf/`. The three slots are `career.json`, `career-2.json` and `career-3.json`. Beside them are `hall.json` with the hall of fame and `career.settings.json` with the preferences. Changes save when paused and about every eight seconds during play. A file that cannot be read is left untouched, and the game displays a warning. To use a separate folder, run `PLATZELF_SAVE="$HOME/platzelf-second/career.json" cargo run --release`.

Version 0.2.0 cannot open careers from version 0.1.0 (`karriere.json`). Those files stay where they are.

## Build and verification

Install Rust, Cargo and Apple’s command-line tools on an Apple Silicon Mac. The bundle script signs the app locally. All stadiums, grounds and portraits are included as images. Blender is only needed to change them.

```sh
git clone https://github.com/HendrikReh/platzelf.git
cd platzelf
./bundle.sh
open dist/Platzelf.app
```

To run directly from source and check the project, use

```sh
cargo run --locked --release
cargo test --locked --release
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
```

The build used Rust 1.100.1, Bevy 0.17.3 and bevy_egui 0.38.1. The target-specific Cargo configuration tunes release code for the local processor. Rebuild on the intended Mac for machine-specific optimization. The package uses the system font where available, pre-rendered images, lightweight overlays and reduced redraw rates while paused. The release executable was verified as arm64 and reported Metal on an Apple M4 Pro.

A window capture is available for smoke testing. Set `PLATZELF_PREVIEW` to an absolute PNG output path to capture the app once the images are loaded and then exit.

Long-term balance is checked by simulating whole careers. These tests take several minutes and are skipped by default.

```sh
cargo test --locked --release thirty_seasons -- --ignored --nocapture
```

## Language files

All visible text lives in [assets/text](assets/text), with one file each for [English](assets/text/en.json) and [German](assets/text/de.json), plus the stories and names. A test makes sure that both languages are complete and that no visible text hides in the code.

## Artwork

Three scripts render all images from generated Blender scenes. Running them replaces the exported files.

- [stadium.py](art/stadium.py) renders the five stadium stages from above, each in summer, in autumn, with snow and under floodlights.
- [grounds.py](art/grounds.py) renders the club grounds and every building at each level.
- [portraits.py](art/portraits.py) renders the layers the game combines into low-poly faces.

```sh
/Applications/Blender.app/Contents/MacOS/Blender --background --python-exit-code 1 --python art/stadium.py
```
