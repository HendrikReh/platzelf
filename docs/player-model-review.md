# Platzelf player model and football training science

26 December 2026 · Design review for a fictional adult amateur league

**Make training depend on what each player actually did.** Keep the two evening sessions, the familiar player card and the tactical heatmap. The most useful new decision for a manager is who should practise which action this week, at what intensity, and how to tell if it helped.

This is a targeted evidence review and a reading of the Rust simulation. The recommendations below are game design proposals. Most published work comes from structured club environments, often male professional or youth teams. The evidence supports distinguishing types of work and recovery. It cannot specify ratings, recovery times or development coefficients for a fictional Kreisliga squad.

## What the simulation currently rewards

| Priority | Finding in the source | Consequence for the manager |
|---|---|---|
| 1 | [Weekly training](../src/training.rs#L80-L109) adds two positive recovery values to each player's final fitness. Every squad member receives the same drill gains. Match time above 30 minutes adds a small generic bonus. | Reversing hard and easy days changes nothing. A substitute and a starter can finish at different fitness levels, but the training itself demands the same from both and never costs either of them fitness. |
| 1 | [Movement](../src/pitch.rs#L240-L286) gives the nearest presser the only fast running mode. Even a fresh supporting attacker moves at most 1.96 × 1.02 × 1.15 ≈ 2.30 m/s. Fatigue is proportional to metres at a given pressing setting, endurance and training plan. | A winger cannot sprint into space. A map can show where the winger stood, yet it cannot tell the manager whether the winger repeatedly outran a defender. Fix movement before interpreting sprint statistics. |
| 1 | [The adviser](../src/training.rs#L169-L226) uses up to three matches. Below 47% possession it suggests passing. A cumulative gap above 0.8 between expected goals and goals can suggest finishing. Earlier rules can take both slots. | A counterattacking side can follow its plan successfully and still get passing advice. A few misses can look like a training problem. |
| 2 | [Development](../src/profile.rs#L145-L174) adds 0.13 or 0.18 to every targeted attribute. Technique raises both feet equally. Endurance raises sprint and endurance equally. | A player attending 44 identical sessions would gain 5.72 or 7.92 points before caps. Weak-foot practice cannot close the gap until one foot hits the cap. There is little incentive to individualise. |
| 2 | [Role ratings](../src/profile.rs#L79-L110) feed [open-play shots](../src/pitch.rs#L299-L319). A striker has no dedicated open-play finishing attribute. Generic skill supplies 89.6% of the keeper's rating before foot and fitness adjustments. [Finishing](../src/restarts.rs#L134-L155) adds 5% relative conversion per session to every shot type, including penalties. | A header specialist can become the best option for a ground shot. Practising crosses boosts direct free kicks. Two keepers with identical generic skill and distribution cannot differ in shot-stopping ability at equal foot skill and fitness. |

## What to represent in each player

**Long-term ability.** Keep dribbling, tackling, passing, both feet, heading and the four restart skills. Add first touch, decisions under pressure and open-play finishing. Give keepers positioning, shot-stopping and command of crosses, reusing passing for distribution. Let the displayed role rating summarise those abilities. Resolve a specific action from the abilities it uses. A [review of goalkeeper demands](https://pubmed.ncbi.nlm.nih.gov/30144021/) highlights the importance of infrequent explosive saves alongside involvement in possession.

**Movement capacity.** Separate first steps, maximum speed, braking and recovery between bursts from aerobic endurance. A [2026 repeated-sprint meta-analysis](https://www.frontiersin.org/journals/physiology/articles/10.3389/fphys.2026.1745959/full) found improvements in repeated sprints and changes of direction, with no clear overall gain in aerobic capacity or jumping. A [network meta-analysis of 31 trials](https://pubmed.ncbi.nlm.nih.gov/42318269/) supports strength work for acceleration and jumping, with varying certainty. Give strength and speed work distinct effects.

**Height and body mass.** Keep both visible. [The current formula](../src/profile.rs#L131-L144) uses mass to help contact and reduce pace. Use height as a starting point for reach, then combine jumping, timing and heading for an aerial duel. Combine mass, balance and strength for shielding. Set acceleration and speed independently so the game can produce a fast, powerful centre-back and a shorter player who consistently times jumps well.

**Readiness today.** Keep one simple matchday indicator with reasons on click. Internally track short-lived fatigue from repeated efforts separately from residual fatigue that can last into the week. Record minutes, fast runs, accelerations and hard stops alongside perceived effort. The latter is a simulated player report. A [review of load measures](https://pubmed.ncbi.nlm.nih.gov/33800275/) distinguishes external work from internal response. A [study of 24 amateur players](https://pubmed.ncbi.nlm.nih.gov/36187710/) observed positional differences in several running measures on one training day. A [2025 professional recovery review](https://pubmed.ncbi.nlm.nih.gov/40845278/) found some impairments persisted at 72 hours with considerable variation. Avoid a universal recovery deadline or an injury prediction from one score.

**Learning and team coordination.** Process sessions in date order. Account for attendance, time spent, exercise intensity and relevant repetitions. Let repeated exposure gradually improve ability with diminishing gains, while rehearsal of a particular run improves familiarity between the players involved. A missed session due to work has no practice benefit. Floodlights can improve access to training. A coach can improve feedback or group assignment. Neither needs a direct physiological bonus.

## A coaching decision the heatmap could support

Imagine the manager intends to counter down the left. The heatmap shows the left midfielder receiving deep. The team has 42% possession. Neither observation establishes that the plan failed. Add an event layer to the existing tactical periods and show counts alongside rates.

| Observation in comparable phases | Plausible explanation | Training or tactical response |
|---|---|---|
| The winger is rarely available beyond the defender. | The starting position or timing of the run may be wrong. | Review the run target. Rehearse a directional transition with the full-back and midfielder on a longer pitch. |
| The winger is available, but loses the first touch under pressure. | Receiving angle, chosen foot or nearby support may be the constraint. | Use a tight directional 4v4 with two support players. Reward a controlled exit after receiving under pressure. |
| The team escapes pressure and creates good shots but scores none. | Finishing variance is plausible. | Inspect shot location, type and pressure over more comparable chances before replacing a session. |

For example, show **7 losses from 18 pressured receptions** on the left, broken down by player, score state and tactical period. Flag the small sample. On Tuesday give heavily loaded starters a lighter version and give available low-minute players more repetitions. On Thursday rehearse the exit into open space with the expected starters. After several comparable matches, compare losses per ten pressured receptions **and** successful forward exits. Measuring both prevents safe backwards passes from looking like successful counterattacks. This example uses illustrative numbers. The game would need to record receptions, pressure and outcomes.

The exercise choice follows a [2026 synthesis of 37 reviews](https://pubmed.ncbi.nlm.nih.gov/42807733/). Smaller spaces tend to increase technical involvement and acceleration or braking frequency. Maximum-speed exposure usually requires more space. A [systematic review of football skill learning](https://pubmed.ncbi.nlm.nih.gov/34925173/) supports practising decisions in representative situations. Isolated repetitions can improve technique, though transfer into matches is less established.

### How much should the coach trust xG?

Nine independent shots with a 10% scoring probability each produce 0.90 expected goals. The chance of scoring zero is 0.9⁹ ≈ **39%**. That ordinary outcome can already trigger the current finishing rule. Preserve the distinction between chance quality and execution. Improve baseline xG with shot angle, body part, pressure and keeper location, as illustrated by [research using positional and event data](https://www.frontiersin.org/journals/sports-and-active-living/articles/10.3389/fspor.2021.624475/full). Keep shooter ability separate. Show uncertainty and allow the coach to say that there is too little evidence to change the plan.

## How to judge the redesign

Start with one complete scenario, the left-wing counter. Reuse the deterministic match seeds and compare distributions over opponents and score states. A successful redesign should pass four checks.

1. A player can sprint into space. Equal distances at steady speed and in repeated bursts produce different immediate fatigue.
2. Moving the harder session closer to the match can reduce readiness. A player missing practice receives no drill gains. A reserve can develop through useful extra work.
3. Targeted weak-foot training can narrow the foot gap. Penalty practice leaves unrelated shot types alone. A stronger keeper can improve saves without improving distribution.
4. A low-possession team executing its plan well receives no automatic correction. Across many simulated shots, groups assigned similar xG should score at roughly that rate on average. Test this separately for open play, headers and restarts.

These are simulation checks. Establishing realism would also require observations from comparable amateur teams.
