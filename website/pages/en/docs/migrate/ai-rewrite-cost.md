<script>
import RewriteCost from "../../../../components/docs/RewriteCost" with { island: "load" }
</script>

---
title: "What does an AI rewrite cost? 57 published bills"
description: "57 published bills from people and teams who let AI agents move a program to another language. The middle: less than 1 cent per line of old code."
---

# What does an AI rewrite cost?

**A bit less than 1 cent per line of old code, so about $420 for 50,000 lines. That is the middle of 38 published bills. Half of them lie between 0.4 and 4 cents a line. The cheapest is at 0.01 cents, the most expensive at 83.**

We looked for people and teams who let AI agents move a program to another language and then published the bill. We found 57 bills and checked every number at its source. 38 of them also tell how big the old program was. Try your own size:

<RewriteCost />

## 38 bills with a size

The biggest bill comes first. **In use** means that the new version has replaced the old one.

| Project | Lines before | Bill | Cents a line |
| --- | ---: | ---: | ---: |
| [Bun](https://bun.com/blog/bun-in-rust), Zig to Rust, **in use** | 535,496 | $165,000 | 31 |
| [GitHub Copilot’s runtime](https://github.blog/ai-and-ml/generative-ai/migrating-the-github-copilot-runtime-to-rust-using-copilot/), TypeScript to Rust, **in use** | 430,000 | $120,000 | 28 |
| [App for more than 60 countries](https://juejin.cn/post/7682968536332697646), Dart to Kotlin and Swift, **in use** | 716,215 | $70,000 | 9.8 |
| [A copy of curl](https://daniel.haxx.se/blog/2026/11/17/actual-curl-rewrites-in-rust/), C to Rust | 200,000 | $8,600 | 4.3 |
| [Six small language interpreters](https://arxiv.org/abs/2606.27122), C to Rust | 71,029 | $5,837 | 8.2 |
| [eZeus, a city-building game](https://carterappleton.com/blog/porting-zeus-to-the-browser/), C++ to TypeScript | 155,000 | $5,747 | 3.7 |
| [NICAM, a climate model](https://arxiv.org/abs/2610.41313), Fortran to C++ | 140,000 | $5,589 | 4.0 |
| [freediag, a car diagnosis tool](https://boro-software.com/blog/freediag-port-to-rust-results/), C to Rust | 30,000 | $2,771 | 9.2 |
| [Zopfli, a compressor, in 2024](https://arxiv.org/abs/2412.14234), C to Rust | 3,000 | $2,500 | 83 |
| [cBioPortal’s backend](https://ino.bio/cbioportal-go-rewrite/), Java to Go | 130,000 | $2,000 | 1.5 |
| [57 small BSD tools](https://arxiv.org/abs/2510.03879), C to Rust | 27,268 | $1,634 | 6.0 |
| [Diat, a phone app](https://www.linkedin.com/posts/muzammil-developer_i-ported-diat-from-flutter-to-native-swift-activity-7515403168680226816-1Ol8), Dart to Swift | 247,000 | $1,300 | 0.53 |
| [Compiler of the Gleam language](https://pietroppeter.github.io/gleam-in-nim/devlog/what-it-took/), Rust to Nim | 135,313 | $1,267 | 0.94 |
| [pdfTeX](https://arxiv.org/abs/2612.21108), WEB to Rust | 43,231 | $1,238 | 2.9 |
| [Software of a clothing maker](https://tomassetti.me/legacy-modernization-llms-measured/), RPG to Java | 603,000 | $1,102 | 0.18 |
| [Endless Expedition, a game server](https://sigsegv.land/blog/migrating-typescript-to-csharp-accurately/), TypeScript to C#, **in use** | 20,478 | $700 | 3.4 |
| [21 small C programs](https://arxiv.org/abs/2409.10506), C to Rust | 20,670 | $695 | 3.4 |
| [Pi, a coding agent](https://stellarlink.co/articles/42%E5%85%83%E6%8A%8A19%E4%B8%87%E8%A1%8C-pi-typescript-%E9%87%8D%E6%9E%84%E6%88%90-pig-go), TypeScript to Go | 188,000 | $673 | 0.36 |
| [Pele, a diagram library](https://pietroppeter.github.io/nimaki/devlog/looking-back/), TypeScript to Nim | 53,264 | $629 | 1.2 |
| [App with legal information](https://thinhcorner.com/writing/expo-to-native), TypeScript to Swift and Kotlin | 19,200 | $528 | 2.8 |
| [Seven open source libraries](https://arxiv.org/abs/2605.14634), seven pairs of languages | 71,362 | $506 | 0.71 |
| [Web version of tapStory, a beta](https://owenmathews.name/blog/2026/05/tapstory-web.html), Objective-C to JavaScript | 80,000 | $425 | 0.53 |
| [rune, a text editor](https://iurii.net/en/blog/posts/software-engineering/i-used-fable-to-rewrite-65kloc-to-rust/), Go to Rust, **in use** | 65,000 | $400 | 0.62 |
| [Vinylogue, a music app](https://twocentstudios.com/2025/06/22/vinylogue-swift-rewrite/), Objective-C to Swift, **in use** | 6,466 | $353 | 5.5 |
| [Pi Dash’s backend](https://airepublic.com/blog/pi-dash-self-evolution-experiment/), Python to Rust, **in use**, at a special price | 101,000 | $350 | 0.35 |
| [Parts of 12 C projects](https://dev.to/mariusmomeu/i-spent-174-transpiling-12-open-source-c-projects-28k-lines-to-rust-heres-what-happened-3g9i), C to Rust | 28,000 | $174 | 0.62 |
| [Pilot Episode, a game](https://virtuslab.com/blog/ai/agents-for-legacy-code-migration), C++ to Rust | 20,000 | $150 | 0.75 |
| [Python part of MLX, in 2024](https://news.ycombinator.com/item?id=41014052), Python to TypeScript | 15,000 | $70 | 0.47 |
| [12 parts of shopping mall software](https://arxiv.org/abs/2608.28972), Visual Basic 6 to C# | 35,970 | $50.29 | 0.14 |
| [Zopfli again, in 2025](https://rjp.io/blog/2025-06-17-unreasonable-effectiveness-of-fuzzing), C to Rust | 4,774 | $50 | 1.0 |
| [JustHTML, an HTML parser](https://simonwillison.net/2025/Dec/15/porting-justhtml/), Python to JavaScript | 7,611 | $29.41 | 0.39 |
| [Production planning of a furniture maker](https://tomassetti.me/legacy-modernization-llms-measured/), RPG to Java | 15,100 | $25.58 | 0.17 |
| [Medicare’s hospital payment calculator](https://www.rohitkelapure.com/legacybench/index.html), COBOL to Java | 41,918 | $12.69 | 0.030 |
| [bukio, a bookkeeping tool](https://www.linkedin.com/posts/evankempen_github-erikvankempenbukio-cli-agent-first-activity-7504262022293934080-jNDo), JavaScript to Rust, **in use** | 37,250 | $12 | 0.032 |
| [Eight small COBOL programs of a study](https://doi.org/10.5281/zenodo.23996134), COBOL to Rust and Java | 2,878 | $7.41 | 0.26 |
| [Three COBOL demo programs](https://www.nool.dev/research/cobol-to-java-migration), COBOL to Java | 1,500 | $7.12 | 0.47 |
| [Doom, in one pass](https://github.com/ColinWWW/Referee), C to Rust | 42,000 | $5.31 | 0.013 |
| [cJSON, a small library](https://doi.org/10.3390/fi18090471), C to Rust | 3,200 | $3 | 0.094 |

Many of these people have a monthly plan and paid less than this. The table shows what the same tokens cost at the normal price, so that you can compare the projects. Only Pi Dash’s backend had a special price. At the normal one, its tokens would cost more than $7,000. [How we counted](#how-we-counted)

## Two numbers decide the bill

**How many tokens the agents use for a line, and what a million tokens costs.** Some projects published both:

| Project | Tokens per old line | Price per million | Cents a line |
| --- | ---: | ---: | ---: |
| Pi Dash’s backend | 481,000 | $0.007 | 0.35 |
| GitHub Copilot’s runtime | 317,000 | $0.88 | 28 |
| Bun | 147,000 | $2.10 | 31 |
| eZeus | 64,000 | $0.58 | 3.7 |
| Compiler of Gleam | 23,000 | $0.41 | 0.94 |
| Software of a clothing maker | 5,200 | $0.35 | 0.18 |
| Shopping mall software | 1,300 | $1.10 | 0.14 |

The price is the whole bill divided by all tokens, also by the cheap ones that the agents only read again.

**More tokens mean more checking.** For the shopping mall software, the AI wrote every part once. That was cheap, but only 70% of the rules and database steps worked as before, and 47% in the hardest parts. For Bun, 64 agents at a time worked for 11 days, until the whole test suite passed.

**The model sets the price.** Pi Dash used more tokens per line than GitHub Copilot and paid 80 times less per line. Its agents ran on a Meta model in contributor mode: the tokens are very cheap, and Meta may train on your code. Since 16 December 2026 you [need a subscription](https://dev.meta.ai/docs/pricing-rate-limits) for that.

## Where the money goes

- **Reading again.** An agent reads its whole conversation again at every step. That was 92% of all tokens for Bun and 96% for GitHub Copilot. These tokens are cheap, but there are very many of them. For eZeus they were 79% of the bill, while writing all the code and tests cost about $151.
- **Checking.** [In one study](https://doi.org/10.5281/zenodo.23996134), moving eight small COBOL programs to Rust and Java cost about $7. Proving that they still do the same cost another $3,130.
- **Reviewing.** The two new apps with legal information cost $118 and $115. Putting them together and releasing them cost $293, because 19 agents reviewed both apps over and over.
- **Starting over.** The first try at the TypeScript compiler used tokens for more than $400,000 and never got past 84%. The second one, with another model, was at $24,047 after two weeks.
- **Waiting.** One single agent of eZeus cost $734, most of it for reading its conversation again while it waited for the tests. Five agents had started them at the same time, so they took 99 minutes instead of 7.

## How to keep the bill small

1. **Move one part first.** Its bill shows you your own price per line. Somebody else’s can be 100 times too low or too high.
2. **Build the check before the code.** Record what the old program answers and compare after every step. Then the agents don’t have to guess, and a second try is less likely. When you move to Rust, [Rust Anything does this for free](/docs/whole-apps/record-replay).
3. **Start a fresh session for each part.** Customer.io kept one session for months, and most of its bill was for reading the old conversation again.
4. **Give routine work to a cheaper model.** Bedrock’s team thinks that this would have cut its $44,776 in half.
5. **Don’t let many agents run all tests at the same time.** They slow each other down, and an agent that waits costs money too.

## Is a cheap rewrite any good?

**You only know after you have checked it.** The software of the clothing maker and the furniture maker moved for less than 0.2 cents a line. Then people looked closely and [found errors in every translation they examined](https://tomassetti.me/legacy-modernization-llms-measured/).

A high bill is no guarantee either. Bun’s team knows of 19 new bugs after the move. GitHub Copilot’s team counted dozens and caught some of them before a release. All of these are fixed.

## Your own hours come on top

GitHub Copilot’s port took roughly three weeks of one developer, Psalm about 100 hours, Endless Expedition 7 or 8 hours, and MiniJinja about 45 minutes.

Without AI agents it takes much longer. Bun’s maker thinks that three engineers would have needed about a year. Two companies used converter programs and their own developers: one in Spain needed 11 months and [€318,000 for 685,000 lines](https://impulsa3.com/en/software-development/vb6-to-net-migration/), one in Austria 9 months and [€750,000 for 950,000 lines](https://www.infoq.com/news/2009/12/Migrating-VB6-to-.NET/). That is 46 and 79 euro cents a line, wages included.

## 19 more bills

Each of these leaves something out, mostly the size of the old program. So they are not in the calculator.

| Project | Bill | What is missing |
| --- | ---: | --- |
| [Bedrock’s gateway for video apps](https://tech.bedrockstreaming.com/2026/12/03/rewriting-a-gateway-from-php-to-go-with-agents.html), PHP to Go, **in use** | $44,776 | Size |
| [The TypeScript compiler](https://github.com/pingdotgg/ts-rust), Go to Rust | $24,047 | Size. A first try had cost over $400,000 |
| [Grit, a new Git](https://blog.gitbutler.com/true-grit), C to Rust | $15,000 | Exact numbers. Its maker guesses $10,000 to $15,000 for about 360,000 lines |
| [Freelancer, a space game](https://www.linkedin.com/posts/christopherlege_bevy-rustlang-gamedev-activity-7531620534573387776-HiNu), C++ to Rust | $11,400 | The end. It was still going on |
| [Visual Studio Code](https://github.com/rokartur/rscode/tree/v1.151.0.1), TypeScript to Rust | $10,434 | Size. 411 of 442 parts matched on 11 December |
| [Ghidra’s decompiler](https://github.com/Noelo-Lab/kuna/pull/2), C++ to Rust | $8,253 | Size |
| [A business application](https://gokulakrishna.co/2026/07/31/migrated-350000-line-java-jsp-application-typescript-five-days/), Java to TypeScript | $5,000 | All tokens that were only read |
| [angr’s symbolic engine](https://joncrussell.com/post/are-we-there-yet/), Python to Rust | $4,549 | Size, and the first four months |
| [Customer.io’s e-mail renderer](https://customer.io/learn/how-we-work/email-renderer-go-migration), JavaScript to Go, **in use** | A few thousand dollars | Size and the exact bill |
| [Eleventy, a website builder](https://joshtronic.com/2026/11/22/eleventy-rebuilt-rust/), JavaScript to Rust | $2,252 | Size |
| [Psalm, a code checker](https://mattbrown.dev/articles/from-psalm-to-pzoom), PHP to Rust | $2,000 | Size |
| [AINave’s backend](https://ainave.com/blog/rails-to-rust-migration-with-claude-code), Ruby to Rust, **in use** | $1,050 | Size, and a few sessions |
| [Ravn’s code review service](https://www.linkedin.com/posts/pedromguimaraes_at-ravn-we-rewrote-symphony-our-ai-code-activity-7515905357056081920-aIjx), TypeScript to Go, **in use** | $580 | Size |
| [Part of Ladybird’s JavaScript engine](https://podscripts.co/podcasts/tech-over-tea/ladybird-browser-is-in-for-a-rusty-future-andreas-kling), C++ to Rust | Less than $500 | Size. The price of monthly plans, told from memory in a podcast |
| [JSONata, a query language](https://www.reco.ai/blog/we-rewrote-jsonata-with-ai), JavaScript to Go, **in use** | $400 | Size |
| [Econumo, a budget app](https://kuznetsov.dev/blog/econumo-php-to-go/), PHP and Vue to Go and React, **in use** | $225 | The normal price. This is one month of two plans |
| [MiniJinja, a template library](https://lucumr.pocoo.org/2026/1/14/minijinja-go-port/), Rust to Go | $60 | Size |
| [browser-use, an automation library](https://randomlabs.ai/blog/porting-a-library-with-slate), Python to TypeScript | $58 | Size. The bill is an estimate, and they stopped at the first working example |
| [Morfeusz, a word analyser](https://blog.danieljanus.pl/claude-nlp/), C++ to Java | $50 | Size. Only a part moved, and the bill is a guess |

## How we counted

- **The projects:** AI agents moved code from one language to another, and the people who did it published the bill.
- **The bill:** the normal price of the tokens, without the discount of a monthly plan. Where that is different, the table says so. If there are two numbers for the same try, we took the higher one. Some makers only know it roughly.
- **The lines:** the old code, as its makers counted it. Some count comments, settings or tests, others don’t. We counted three ourselves: JustHTML, Vinylogue and Zopfli in 2025.
- **The middle:** half of the bills are lower and half are higher.
- **What is missing:** the failures. Few people publish the bill for something that didn’t work, so the real middle may be higher.
- None of these pages mentions Rust Anything.
- Checked on 1 January 2027. Do you know another bill? [Tell us](https://github.com/erkamyaman/rust-anything/issues/new).

## Questions

### How much does it cost to rewrite code in Rust with AI?

17 of the 38 bills are for a move to Rust alone. Their middle is higher: about 3 cents a line, or $1,400 for 50,000 lines. Half of them lie between 0.6 and 8 cents a line.

### How many tokens does an AI rewrite need?

Between 67 and 481,000 for each line of old code, in the 17 projects that published them. The middle is about 34,000. Most of it is text that the agent reads again, and that costs much less than new text.

### Is it getting cheaper?

For one program, yes. Zopfli moved from C to Rust three times: for about $2,500 in 2024, and later, with newer models, for [$101](https://arxiv.org/abs/2409.10506) and about $50. The teams also worked in different ways, so not all of it comes from the models.

### Does an AI rewrite pay off?

It does when the new version saves something you can count. Reco’s port of JSONata cost $400 and replaced servers for about $300,000 a year. Bedrock’s gateway cost $44,776 in tokens and saves about $3,000 a month, so it needs 15 months, and longer if you count the team’s hours. [When a rewrite pays off](/docs/migrate/rewrite-in-rust)

## Where Pro helps

This page shows what others paid. For your own functions in Python, JavaScript or TypeScript, [Rust Anything Pro](/pro#sample-answer) gives you a token budget from recorded ports of a similar size, and a point where you should stop. If there are too few of them, it says so. It receives sizes, shares and public package names, never your code, file names or function names.

Next: [Cost and speedup](/docs/migrate/cost-and-speedup) · [When a rewrite pays off](/docs/migrate/rewrite-in-rust) · [Programs rewritten in Rust](/docs/migrate/rewritten-in-rust) · [Port checker](/docs/migrate/port-checker)
