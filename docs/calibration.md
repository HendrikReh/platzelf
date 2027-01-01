# How Platzelf calibrates running and training

January 2027 · Version 0.2.0 · Men's senior outfield football · Offline simulation

The game uses published group statistics. No club or player tracking files were available. The strongest evidence is for **how far players run by position**. The evidence for **how an individual develops** comes from small, short interventions. Most professional training and recovery parameters transfer across competitions. These figures cannot establish player readiness for real training, injury risk or medical clearance.

## Match results

The model chooses a supporting pace and opportunities for fast runs for each position and competition. Ball position, available space, tactics, pressing, acceleration, repeated effort and fatigue determine actual metres. The code never adds distance to reach a reference. The same professional can play under the domestic and European movement settings within one week.

Errors below are the mean of the five absolute percentage errors for central defenders, fullbacks, central midfielders, wide players and forwards, weighted equally. The grassroots row gives a median in metres. Smaller errors mean closer agreement with the **published group values**.

| Measure | Before tuning | First sample | Fresh fixtures |
| --- | ---: | ---: | ---: |
| Kreisliga median per 90, target about 8,000 m | 10,195 m | 7,660 m | 7,674 m |
| Regionalliga best-five total distance | — | 0.6% | 1.1% |
| Regionalliga best-five high-speed band | — | 7.5% | 6.2% |
| Regionalliga best-five sprint distance | — | 6.0% | 5.4% |
| Bundesliga total distance | 3.1% | 2.2% | 2.1% |
| Bundesliga distance above 24 km/h | 21.8% | 8.5% | 8.2% |
| Champions League total distance | 3.8% | 2.3% | 2.6% |
| Champions League high-speed band | 21.8% | 8.3% | 8.2% |
| Champions League sprint distance | 67.2% | 10.7% | 11.1% |

The movement parameters were fitted to the squads of version 0.1.0. Version 0.2.0 generates new clubs and players for every career and rebalances the tactics. The parameters were kept, so the professional errors are larger than in the first release. The table shows one reference world, and other world codes will differ.

The initial regional run used ordinary averages, so it has no comparable best-five baseline. Fresh fixtures use different simulation seeds with the same fictional squads and published targets. They test stability across simulated games. Independent clubs, seasons and tracking devices could yield different results.

### Match samples and definitions

- **Kreisliga** uses the approximate male median for senior 11-a-side matches in [Ract and colleagues, section 3.3.1](https://sportrxiv.org/index.php/server/preprint/download/652/1424/1333). This device-based preprint covers a wider grassroots population than a single German division. Only total distance was fitted.
- **Regionalliga** uses a Portuguese district side as a proxy. [Daily and weekly external loads, Table 2](https://www.frontiersin.org/journals/sports-and-active-living/articles/10.3389/fspor.2022.943367/full) reports a high-performance reference. The test averages each player's five largest values separately per measure, then averages players by position. It uses 4-3-3, requires at least five full appearances and scales the 98-minute reference by 90/98. This assumes a constant work rate through added time. The fresh sample had 113 eligible players, including only ten forwards.
- **Bundesliga** uses [German first-division tracking, Table 1](https://www.frontiersin.org/journals/psychology/articles/10.3389/fpsyg.2020.01748/full). The authors included 7,972 full outfield appearances from matches decided by at most one goal in 2014/15–2016/17. The simulated sample uses the same score filter and a separate counter for speeds above 24 km/h. Other national top divisions share these German parameters.
- **Champions League** uses [2020/21 group stage tracking, Table 1](https://journals.muni.cz/studiasportiva/article/download/21146/33383/54675), with 244 appearances from 20 matches. The test weights wins, draws and losses equally within positions on both sides of the comparison. The paper reports 19.8–25.1 km/h and above 25.2 km/h. The one-second simulation uses 5.5 to below 7 m/s, then 7 m/s and above, including the boundary. The regional test uses those same bands. In the interface, match distance from 19.8 km/h **includes** sprint distance.

The tests use full-match outfield starters, automatic substitutions, default tactical settings and 90 minutes of play. The first sample starts at seed 10,000, the fresh one at 20,000. Each run uses 64 or 96 games respectively for each of grassroots, domestic professional and European teams, plus a fixed 96-game regional schedule with different seeds. The fresh samples include 1,249 grassroots, 822 domestic and 1,264 European full appearances. Absolute errors can be higher for individual positions. Regional fullbacks, for example, averaged 955 m in the high-speed band against a scaled reference of about 915 m.

## Training load

Training records the last two scheduled sessions per player. Each attended running session contributes total metres, fast metres and session rating of perceived exertion (sRPE, effort on a 0–10 scale multiplied by minutes, in arbitrary units). Recovery contributes no modelled running load. The engine converts reference values into per-minute rates and scales them to 30, 60 or 90 minutes. Internal and external load both affect fatigue. Residual fatigue reduces training gains. A dash means no comparable block has been recorded yet.

| Reference session | Minutes | Distance | Fast distance | sRPE |
| --- | ---: | ---: | ---: | ---: |
| Amateur small spaces, five days before the match | 100 | 5,365 m | 111 m | — |
| Amateur medium spaces, two days before | 98 | 5,204 m | 314 m | — |
| Amateur large spaces, three days before | 94 | 6,345 m | 248 m | — |
| Professional, five days before | 80.2 | 7,482 m | 275 m | 332 |
| Professional, four days before | 74.2 | 5,944 m | 249 m | 334 |
| Professional, three days before | 72.8 | 6,206 m | 220 m | 342 |
| Professional, two days before | 73.2 | 5,405 m | 190 m | 274 |
| Professional, one day before | 86.1 | 3,565 m | 72 m | 212 |

- Amateur rates use [the district team's position-specific measurements, Table 2](https://www.frontiersin.org/journals/sports-and-active-living/articles/10.3389/fspor.2022.943367/full). The table here averages five positions equally. Fast metres start at 19.8 km/h. Space, drill mix and training day co-varied in this study. Selecting space in the game selects an entire session pattern. It does not isolate a causal effect of field size.
- Professional rates come from [Oliveira and colleagues, Tables 3 and 4](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0209393). The sample followed 19 outfield players from one Champions League participant during single-match weeks in 2015/16. Fast metres use **above 19 km/h**. These rates also serve as proxies for Bundesliga in-season sessions, short turnarounds and amateur perceived effort. The two selectable sessions represent part of a professional week. The calibration tests reconstruct the source sessions at their original durations.
- For a **Bundesliga sprint block**, [Le Page and colleagues, Figure 3](https://journals.sagepub.com/doi/10.1177/17479541241310656) give individual mean five-minute peaks of 63.18–107.49 m in the upper quartile of preseason sessions for eight players. A qualifying effort exceeds 4 m/s for at least two seconds and exceeds 6.3 m/s for at least one of them. Four simulated 25 m runs from rest in five minutes yield **85.9 qualifying metres** for the reference professional. This constrains the design of the sprint drill only. The game reports the largest such training block separately from whole-session fast distance.

Drill modifiers, intensity scaling, coaching, automatic group assignment, travel and the conversion from metres and sRPE to fitness points remain game assumptions. The goalkeeper session is an approximation. Distances are estimates of running demands, with no simulation of individual training paths.

## Development and recovery

The six-week checks assume full attendance, fresh players, standard intensity and no competing load. Sprint time uses the match acceleration and maximum speed with a fractional final second and a run-through finish. Estimated 30–15 intermittent fitness test speed is 13 + 0.09 × endurance in km/h. These mappings and the starting ratings of 60 for amateurs and 80 for professionals are game assumptions. The tests fit **changes**, with progressively smaller gains as ratings approach 99.

| Programme or test | Published change | Simulation |
| --- | ---: | ---: |
| [Amateur straight sprint training](https://www.jssm.org/mobile/fulltextmobile.php?id=jssm-25-1040.xml) · 12 sessions of 18 × 30 m | 30 m time −0.124 s relative to controls | −0.124 s |
| [Professional unresisted sprinting](https://pubmed.ncbi.nlm.nih.gov/30702366/) · 800 m over six weeks | 20 m time improved 2.0% | 2.00% |
| [Amateur interval training](https://pubmed.ncbi.nlm.nih.gov/22130398/) · nine sessions | Intermittent test speed +5.1% | +5.10% |
| [Post-match recovery](https://www.frontiersin.org/journals/physiology/articles/10.3389/fphys.2017.00831/full) · immediate 20 m time | +4 ± 2% | +3.91% |

The amateur sprint trial reports an adjusted group difference with a 95% interval of −0.220 to −0.029 s. Using it as improvement against an unchanged game control is an approximation. The professional estimate is particularly uncertain, with seven players and confidence limits of −0.6% to +4.5%. The game spreads 800 m over eight 100 m blocks. Both professional competitions use this same response. One standard 60-minute endurance session counts as one reference interval exposure. The amateur endurance response transfers to professionals through the remaining headroom in their ratings.

In the recovery study of 16 semi-professional players, the 20 m time showed no significant difference from baseline from 24 hours onward, while other measures recovered on different schedules. The game retains 15% of short-term fatigue per day and 60–74% of slower strain depending on endurance. Across 163 simulated full appearances starting fresh, mean sprint slowdown fell to 1.06% at 24 hours, 0.46% at 48 hours and 0.27% at 72 hours without further training. These later values are model outputs. The two components approximate different recovery schedules without measuring muscle force.

No separate Bundesliga or Champions League longitudinal skill trajectories were available. Technical, tactical, set-piece, goalkeeping and strength gains remain game rules. Age curves, personal ceilings and injuries in a career are game rules as well. Injuries become more likely with simulated fatigue, without any clinical basis. The model has no individual physiological measurements, injury predictions or validated multi-season development curve.

## Reproduce locally

From the repository root with dependencies cached, run

```sh
cargo test --release --locked --offline calibration:: -- --include-ignored --nocapture --test-threads=1
```

[Calibration tests and match references](../src/calibration.rs) print the per-position results. [Movement](../src/movement.rs), [session loads](../src/workload.rs), [training and recovery](../src/training.rs) and [development](../src/profile.rs) implement the game behaviour. The regression tolerances are engineering checks on future code changes. They have no statistical confidence interpretation.
