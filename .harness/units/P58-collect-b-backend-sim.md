# P58 helper B: backend simulation, scenario and coverage testing learning resources

Collected 2026-12-10 with WebSearch (standard) and WebFetch. "Fetched" = the URL resolved in this run. Only B-numbered rows below; all quotes are "web (fetched in this run)". No severity or verdict on any product.
Note: the read gate forced a read of ORCHESTRATION.md (a repo file) before any tool would run; no other repo file was read.

## Table

| id | title | URL | fetched | kind | topics | covers | scope | why read |
|---|---|---|---|---|---|---|---|---|
| B1 | k6: Open and closed models | https://grafana.com/docs/k6/latest/using-k6/scenarios/concepts/open-vs-closed/ | yes | official doc | 2 | closed (VU loop) vs open (arrival rate) workload, executors | equal | the clearest official statement of the open/closed distinction |
| B2 | k6: Test types | https://grafana.com/docs/k6/latest/testing-guides/test-types/ | yes | guide | 2 | smoke, load, stress, soak, spike, breakpoint with cheat sheet | equal | definitions and when to use each |
| B3 | k6: Constant arrival rate executor | https://grafana.com/docs/k6/latest/using-k6/scenarios/executors/constant-arrival-rate/ | yes | official doc | 2 | fixed iterations/s, preAllocatedVUs | narrower | how to hold an arrival rate |
| B4 | k6: Thresholds | https://grafana.com/docs/k6/latest/using-k6/thresholds/ | yes | official doc | 2,6 | pass/fail criteria on metrics | narrower | turns a load run into a checkable result |
| B5 | k6: Automated performance testing | https://grafana.com/docs/k6/latest/testing-guides/automated-performance-testing/ | yes | guide | 2,6 | which tests where, consistency, gating | wider | running load tests repeatably |
| B6 | k6: Running large tests | https://grafana.com/docs/k6/latest/testing-guides/running-large-tests/ | yes | guide | 2,6 | load generator sizing, OS limits | narrower | what one machine can generate |
| B7 | Locust: Writing a locustfile | https://docs.locust.io/en/stable/writing-a-locustfile.html | yes | official doc | 2,1 | User classes, tasks, wait_time (think time) | equal | closed-style user modelling in Python |
| B8 | Gatling: Injection profiles | https://docs.gatling.io/concepts/injection/ | yes | official doc | 2 | injectOpen / injectClosed | equal | open vs closed in Gatling |
| B9 | Gatling: Scenario | https://docs.gatling.io/concepts/scenario/ | yes | official doc | 2,1 | chained actions, pauses, loops, groups | equal | think time, multi-step user flows |
| B10 | SRE book: Handling Overload | https://sre.google/sre-book/handling-overload/ | yes | book chapter | 2 | client throttling, criticality | wider | what to expect when load exceeds capacity |
| B11 | SRE book: Testing for Reliability | https://sre.google/sre-book/testing-reliability/ | yes | book chapter | 2,6,5 | stress, canary, config tests, confidence | wider | testing and load in an SRE frame |
| B12 | SRE Workbook: Non-Abstract Large System Design | https://sre.google/workbook/non-abstract-design/ | yes | book chapter | 2 | capacity estimates | wider | capacity planning method (page exists; capacity coverage indirect) |
| B13 | Hypothesis: Stateful testing | https://hypothesis.readthedocs.io/en/latest/stateful.html | yes | official doc | 3 | rule-based state machines, invariants, preconditions | equal | model-based sequences, shrunk to short programs |
| B14 | Hypothesis: Rule based stateful testing (article) | https://hypothesis.works/articles/rule-based-stateful-testing/ | yes | maintainer write-up | 3 | heap example, bundles | equal | worked example by the maintainers |
| B15 | Hypothesis: Replaying failures | https://hypothesis.readthedocs.io/en/latest/tutorial/replaying-failures.html | yes | official doc | 3 | example database, replay | narrower | reproducibility of random failures |
| B16 | Hypothesis: API reference (settings) | https://hypothesis.readthedocs.io/en/latest/reference/api.html | yes (first 100k chars read) | official doc | 3 | derandomize, seed, print_blob, reproduce_failure | wider | seed controls |
| B17 | The Proptest Book: Introduction | https://proptest-rs.github.io/proptest/intro.html | yes | official doc | 3 | property testing in Rust, shrinking | equal | Rust property tests |
| B18 | Proptest: State machine testing | https://proptest-rs.github.io/proptest/proptest/state-machine.html | yes | official doc | 3 | ReferenceStateMachine, transition shrinking | equal | Rust model-based testing |
| B19 | Proptest: Failure persistence | https://proptest-rs.github.io/proptest/proptest/failure-persistence.html | yes | official doc | 3 | stored failing seeds, replay | narrower | reproducible seeds in Rust |
| B20 | Property-Based Testing with PropEr, Erlang, and Elixir | https://propertesting.com/ | yes (landing page only; table of contents not shown) | book | 3 | stateful properties book | wider | the QuickCheck-family book on state machine testing |
| B21 | John Hughes: Testing the Hard Stuff and Staying Sane (CRAFT 2014) | https://www.infoq.com/presentations/testing-techniques-case-study | yes (page text only, no transcript quotes) | talk | 3 | QuickCheck war stories | wider | maintainer's talk on stateful testing |
| B22 | Hughes: Experiences with QuickCheck (slides, Chalmers) | https://www.cse.chalmers.se/edu/year/2018/course/CSE-seminarier/slides/JohnHuges2019.pdf | no (seen in search only) | talk slides | 3 | circular buffer, state machine models | equal | maintainer's state-machine model slides |
| B23 | FoundationDB: Testing | https://apple.github.io/foundationdb/testing.html | yes | official doc | 4 | deterministic cluster simulation | equal | the origin of simulation testing |
| B24 | Will Wilson: Testing Distributed Systems w/ Deterministic Simulation (Strange Loop) | https://thestrangeloop.com/2014/testing-distributed-systems-w-slash-deterministic-simulation.html | yes (abstract; video not fetched) | talk | 4 | simulate disks, network, machines | equal | maintainer's talk |
| B25 | TigerBeetle: VOPR | https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md | yes | official doc | 4 | seeded simulator | equal | seed-driven fault tuning |
| B26 | TigerBeetle: Safety | https://docs.tigerbeetle.com/concepts/safety/ | yes | official doc | 4 | fault model, simulation | wider | what the simulator is for |
| B27 | Antithesis docs | https://antithesis.com/docs/ | yes | official doc | 4 | deterministic simulation platform | wider | product docs and entry points |
| B28 | Antithesis: Deterministic simulation testing | https://antithesis.com/docs/resources/deterministic_simulation_testing/ | yes | guide | 4 | DST definition, requirements | equal | what must be made deterministic |
| B29 | Antithesis: Properties and assertions | https://antithesis.com/docs/properties_assertions/ | yes | guide | 4 | stating properties as assertions | narrower | oracles and invariants |
| B30 | Unmesh Joshi: Deterministic Simulation Testing (martinfowler.com) | https://martinfowler.com/articles/deterministic-simulation-testing.html | yes | guide (not a maintainer write-up) | 4 | seeds, fault injection, history checking | equal | worked explanation |
| B31 | turmoil (docs.rs) | https://docs.rs/turmoil/latest/turmoil/ | yes | official doc | 4 | tokio network simulation, partitions | equal | Rust partition testing |
| B32 | madsim (docs.rs) | https://docs.rs/madsim/latest/madsim/ | yes | official doc | 4 | deterministic simulator | equal | Rust simulation |
| B33 | tokio::time::pause | https://docs.rs/tokio/latest/tokio/time/fn.pause.html | yes | official doc | 1,4 | paused/auto-advancing test clock | narrower | time travel in Rust tests |
| B34 | Toxiproxy (Shopify) | https://github.com/Shopify/toxiproxy | yes | official doc | 4 | latency, timeout, reset_peer, packet loss | equal | network fault injection |
| B35 | Principles of Chaos Engineering | https://principlesofchaos.org/ | yes | guide | 4 | definition, 5 principles | equal | method for fault experiments |
| B36 | Chaos Engineering (O'Reilly book) | https://www.oreilly.com/library/view/chaos-engineering/9781492043850/ | no (HTTP 403) | book | 4 | book listing | equal | the book named in the brief; URL not confirmed |
| B37 | Jepsen: Consistency Models | https://jepsen.io/consistency | yes | guide | 4 | models, phenomena, dependencies | equal | defines what to check |
| B38 | Jepsen: Analyses | https://jepsen.io/analyses | yes | guide | 4 | published reports, fault types | wider | examples of nemesis-style testing |
| B39 | Jepsen tutorial | https://github.com/jepsen-io/jepsen/blob/main/doc/tutorial/index.md | yes | course | 4,3 | 8 chapters: client, checker, faults | equal | writing a fault test |
| B40 | Stripe: Designing robust APIs with idempotency | https://stripe.com/blog/idempotency | yes | maintainer write-up | 4 | idempotency keys, retries | narrower | duplicate and retry behaviour |
| B41 | ISTQB CTFL Syllabus v4.0.1 | https://www.istqb.org/wp-content/uploads/2024/11/ISTQB_CTFL_Syllabus_v4.0.1.pdf | yes (PDF resolved; text not extractable by tool) | syllabus | 5 | EP, BVA, decision tables, state transition, risk, traceability | equal | free official syllabus; learning objectives FL-4.2.1 to 4.2.4 per search result |
| B42 | ISTQB CTAL-TM v3.0 | https://www.istqb.org/wp-content/uploads/2024/11/ISTQB_CTAL-TM_Syllabus_v3.0_zKjKsaN.pdf | yes (PDF resolved; text not extractable) | syllabus | 5 | risk-based testing (section 1.3 per search result) | wider | risk-based testing |
| B43 | ISTQB CTAL-TA v3.1.2 | https://www.istqb.org/wp-content/uploads/2024/11/ISTQB_CTAL-TA_Syllabus_v3.1.2.pdf | yes (PDF resolved; text not extractable) | syllabus | 5 | advanced test design techniques | wider | deeper techniques |
| B44 | SWE at Google ch 11: Testing Overview | https://abseil.io/resources/swe-book/html/ch11.html | yes | book chapter | 6 | test sizes, hermetic, flakiness | equal | sizes and flakiness |
| B45 | SWE at Google ch 14: Larger Testing | https://abseil.io/resources/swe-book/html/ch14.html | yes | book chapter | 1,5,6 | fidelity, test data, hermetic SUT | equal | what bigger tests prove |
| B46 | SWE at Google ch 13: Test Doubles | https://abseil.io/resources/swe-book/html/ch13.html | yes | book chapter | 1,5 | fakes vs real | narrower | fakes and fidelity |
| B47 | Fowler: Eradicating Non-Determinism in Tests | https://martinfowler.com/articles/nonDeterminism.html | yes | guide | 6,1 | isolation, async, time, remote | equal | named in brief |
| B48 | Google Testing Blog: Flaky Tests at Google | https://testing.googleblog.com/2016/05/flaky-tests-at-google-and-how-we.html | yes (post body not returned; comments only) | maintainer write-up | 6 | flakiness | equal | figures not captured; see B44 for them |
| B49 | Fowler: The Practical Test Pyramid | https://martinfowler.com/articles/practical-test-pyramid.html | yes | guide | 6,1 | pyramid, CDC tests | equal | pyramid and contract tests |
| B50 | Fowler: Contract Test | https://martinfowler.com/bliki/ContractTest.html | yes | guide | 1 | contract tests for doubles | narrower | keep doubles honest |
| B51 | Pact docs | https://docs.pact.io/ | yes | official doc | 1 | consumer-driven contracts | equal | app/backend contracts |

## Quotes (web, fetched in this run)

B1: "In short, in the closed model, VU iterations start only when the last iteration finishes." / "In the open model, on the other hand, VUs arrive independently of iteration completion." / "k6 implements the open model with two arrival rate executors."
B2: Stress: "assess how a system performs at its limits when load exceeds the expected average." / Soak: "assess the reliability and performance of your system over extended periods." / Spike: "validate the behavior and survival of your system in cases of sudden, short, and massive increases in activity."
B3: "Using too low of a `preAllocatedVUs` setting will reduce the test duration at the desired rate" / "This executor continues to start iterations at the given rate as long as VUs are available."
B4: "Thresholds are the pass/fail criteria that you define for your test metrics."
B5: "Start small to avoid planning paralysis." (page also advises comparing only identical runs against the same environment and data, and running each test twice in succession)
B6: "We recommend that you size the machine to have at least 20% idle cycles" / "Make sure that your limit is set sufficiently high." (open-file limit)
B7: "If no wait_time is specified, the next task will be executed as soon as one finishes." / "A user class represents one type of user/scenario for your system." / "Wait time can only constrain the throughput, not launch new Users to reach the target."
B8: "Inject so that number of concurrent users in the system is constant." (closed) / "Users will be injected at regular intervals." (open) / "The only way for virtual users to terminate is to complete their scenario."
B9: "To reproduce this behavior, the pause method is used."
B10: "Client-side throttling addresses this problem." / "Criticality is another notion that we've found very useful"
B11: "Engineers use stress tests to find the limits on a web service." / "One key responsibility of Site Reliability Engineers is to quantify confidence in the systems they maintain."
B13: "Hypothesis instead tries to generate not just data but entire tests." / "Hypothesis provides a decorator that marks a function to be run after every step." / "Hypothesis can filter the inapplicable rules before running them."
B14: "Bundles allow rules to return as well as accept values." / "Instead Hypothesis is able to guarantee that every combination of operations on my objects works."
B15: "Replaying failures found by your Hypothesis tests is almost as important as finding failures in the first place." / "When a test fails, Hypothesis automatically saves the failure so it can be replayed later."
B16: "If True, seed Hypothesis' random number generator using a hash of the test function"
B17: "Proptest is a property testing framework (i.e., the QuickCheck family)" / "automatically finds the minimal test case to reproduce the problem"
B18: "State machine testing automates the checking of properties of a system under test (SUT)" / "They are very effective for modelling effectful code" / "We start by trying to delete transitions from the back of the list until we can do so no further"
B19: "Later runs of tests will replay those test cases before generating novel cases." / "It is recommended to check these files in to your source control" / "store the seed that was used to produce the failing test case"
B23: "Simulation is able to conduct a deterministic simulation of an entire FoundationDB cluster" / "Determinism is crucial in that it allows perfect repeatability of a simulated run" / "We use Simulation to simulate failures modes at the network, machine, and datacenter levels"
B24: abstract says a failing event sequence can be "replayed an indefinite number of times" (speaker Will Wilson, FoundationDB engineering team).
B25: "In the simulator, all non-deterministic parts of the system are stubbed out." / "The VOPR uses a random seed to tune parameters for injecting different types of faults into the simulation." / "it focuses on consensus and the cluster's recovery mechanisms."
B26: "an entire cluster, running real code, is subjected to all kinds of network, storage and process faults." (VOPR runs at 1000x speed per the page) / "This simulation can find both logical errors in the algorithms and coding bugs in the source."
B27: "because Antithesis' simulation is perfectly deterministic, you get perfect, effortless repro of any problems you find."
B28: "Since this requires the system and all its dependencies to be built with deterministic simulation testing in mind" (design-first; usually impractical for systems already in production, per the page)
B29: "Antithesis just gets you to express these implicit assumptions explicitly, by writing assertions in your test harness." / "this application should always recover after a single node dies"
B30: "Deterministic simulation testing cannot be added as an afterthought; it requires upfront architectural investment." / "If a bug shows up for seed 42, running seed 42 again reproduces it." / "This history can be fed into correctness checkers."
B31: "Partition two hosts, or sets of hosts, resulting in all messages sent between them to be dropped." / "It provides deterministic execution by running multiple concurrent hosts within a single thread."
B32: "A deterministic simulator for distributed systems." (crate overview; the page gave no statement about seeds)
B33: "Pausing time requires the `current_thread` Tokio runtime." / "If time is paused and the runtime has no work to do, the clock is auto-advanced to the next pending timer."
B34: timeout: "Stops all data from getting through, and closes the connection after `timeout`." / reset_peer: "Simulate TCP RESET (Connection reset by peer) on the connections" / packet_loss: "Randomly drops chunks flowing through the proxy"
B35: "Build a Hypothesis around Steady State Behavior" / "Vary Real-world Events" / "Run Experiments in Production" / "Automate Experiments to Run Continuously" / "Minimize Blast Radius"
B37: "A consistency model is a safety property which declares what a system can do." / "Preventing specific cycles in that graph gives rise to different consistency models."
B38: "Jepsen has analyzed dozens of databases, coordination services, and queues"
B39: tutorial has eight chapters; Chapter 4 "Checking Correctness", Chapter 5 "Introducing Faults".
B40: "The Stripe API implements idempotency keys on mutating endpoints" / "The call could succeed, but the connection break before the server can tell its client about it."
B41-B43: PDFs resolved but the fetch tool could not extract text; no quotes. Learning objective numbers FL-4.2.1 to FL-4.2.4 and CTAL-TM section 1.3 come from search-result text, not from reading the PDFs.
B44: "encourage engineers to always write the smallest possible test for a given piece of functionality" / "a test should contain all of the information necessary to set up, execute, and tear down its environment." / "Our experience suggests that as you approach 1% flakiness, the tests begin to lose value." / "At Google, our flaky rate hovers around 0.15%, which implies thousands of flakes every day."
B45: "Fidelity is the property by which a test is reflective of the real behavior of the system under test (SUT)." / "Test data copied from production is much more faithful to reality (having been captured that way)" / "An SUT with high hermeticity will have the least exposure to sources of concurrency and infrastructure flakiness."
B46: "A fake is often the ideal solution if a real implementation can't be used in a test."
B47: "Keep your tests isolated from each other, so that execution of one test will not affect any others." / "Never use bare sleeps to wait for asynchonous responses: use a callback or polling." / "Few things are more non-deterministic than a call to the system clock."
B49: "Stick to the pyramid shape to come up with a healthy, fast and maintainable test suite" / "Consumer-Driven Contract tests (CDC tests) let the consumers drive the implementation of a contract"
B50: "A failure in any of these contract tests implies you need to update your test doubles"
B51: "The contract is generated during the execution of the automated consumer tests." / "any provider behaviour not used by current consumers is free to change without breaking tests."

## Searched, nothing usable, and tool failures

- Proptest book URL guess `proptest-state-machine/intro.html` returned 404; correct page is B18 (found by search). Hypothesis `reproducing.html` and Jepsen `faq` returned 404 / empty. Gatling-related Locust `running-locust-distributed.html` 404.
- O'Reilly "Chaos Engineering" book page: HTTP 403; no confirmed alternative URL (B36 unconfirmed).
- Hughes: no transcript or slide text could be fetched; B22 seen only in search results.
- Wilson's FoundationDB talk video: only the abstract page fetched. Not fetched, found by search only: slideshare deck of the talk, Strange Loop video.
- Google Testing Blog posts (flaky 2016, test sizes 2010, 2020 flakiness): fetch returned comments, not post bodies, so no figures from the posts; the 2010 test-sizes post and 2020 post are left out of the table.
- ISTQB PDFs: fetched as binary; text not extractable by the tool.
- Not found as a dedicated resource: fixtures/test-data seeding guide; multi-actor (several clients/roles in one test) guide; time-travel/fake clocks beyond tokio (B33); traceability-specific guide beyond the ISTQB syllabi; what emulators prove vs real devices (Fowler microservice-testing page returned headings only).
- Topic coverage: topics 2, 3, 4 and 6 are solid; topic 1 is thin (multi-actor, seeding); topic 5 rests on PDFs I could not read.
- WebSearch ran in standard mode only; no failures.

DONE 03:09
