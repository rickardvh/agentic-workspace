# Resolve a testing design question

Use the relevant section when the [compact selection method](select.md) leaves
a concrete design question. These examples specialise that method; they do not
require every technique, a new library or a separate design document.

## Model intended behaviour

Choose examples and boundaries while shaping material behaviour. Use the
consequence, exposure, reach, reversibility and uncertainty of the failure
to decide how far to go. A small storage change can affect every writer.

| Question | Useful starting point |
| --- | --- |
| Which inputs behave differently? | Representative valid and invalid classes; split a class when its members behave differently. |
| Where does behaviour change? | Boundary values and values just either side, with relevant units and representations. |
| Which rules interact? | Decision tables or constrained combinations, including forbidden outcomes. |
| What depends on history? | Valid and invalid transitions, operation sequences, retries and interruption points. |
| What should hold across many inputs? | Properties or relationships between runs, with generators reaching the relevant categories. |
| Which configurations interact? | Risk-appropriate interaction coverage; pairwise coverage does not establish higher-order correctness. |
| Does the real interface work? | A focused storage, transport, packaging or deployment check with the actual boundary or a justified faithful substitute. |
| Does prose or presentation work for its reader? | Direct inspection or a bounded reader/user exercise; automate stable objective contracts, not subjective quality by word matching. |

Use a representative case when the same requirement and mechanism govern the
class. Split the class at a consequential difference. For instance, a retry
after a transaction rolled back exercises different behaviour from a retry after
commit. Generated cases need a sound expectation and a generator that reaches
the relevant classes. Sample counts alone give no deployment failure rate.
Characterisation can help a risky legacy refactoring, but observed output is not
automatically correct or a permanent compatibility promise. Change expectations
when intended requirements change; a pure refactoring normally preserves them.

For a qualitative judgment, apply the same required outcomes and operating
conditions to each feasible design. For example, trace an expected contract
change through the actual owners and consumers. Describe the affected edits,
coordination and failure risk. Leave unobserved cost open.

## Establish the guarantee at its boundary

When design is still open, consider whether an accepted invariant can be
established by construction or enforced by the operation that owns it. Prefer
a feasible constraint that removes repeated caller judgment when its protection
justifies the added cost and scope. Inspect which inputs and paths reach the
mechanism, who may legitimately bypass it and what it assumes.

Exercise or inspect the guarantee at that boundary, including the relevant
invalid operation where possible. For example, drive an attempted edit through
the real storage interface to check an immutability constraint. A passing result
still leaves event completeness and attribution to their own evidence. If
another writer uses a store without the constraint, reconsider the affected
claim. Preserve required independent review and domain validation.

## Establish correctness and fidelity

An oracle is the basis for deciding whether an outcome is correct. Use an
explicit requirement, independently calculated example, trusted reference or
justified invariant. Computing expected and actual values with the same new
helper can preserve the same mistake on both sides. A round trip can similarly
miss matching encoder/decoder errors; use known examples or interoperability
evidence where that matters.

Choose a stable behavioural boundary with useful failure localisation. It may be
a pure function, component API, local database or full user journey. Private
units are not automatically best because they are cheap, nor end-to-end tests
because they are realistic. A mock returning success does not prove that a
transaction commits or an authority check holds. Control time, latency and
failures with substitutes where useful, while checking relevant fidelity. Keep
additional adapter or environment evidence when it observes risks the shared
semantic tests cannot establish.

## Challenge a selected evaluator

For important new or repaired coverage, check whether it detects the relevant
wrong behaviour when proportionate. Use this method also when asked to examine
a check or when a concrete mismatch could change its use. Start with the
authorised criterion and the actual check, oracle or review method. Choose the
smallest contrast that could distinguish an evaluator defect from a candidate
defect or a decision the evidence leaves open.

- Can a candidate pass the check while violating the criterion? Use an actual
  escape, a pre-fix run or a small fault that preserves the proxy where practical.
- Can a valid alternative satisfy the criterion while changing an incidental
  implementation choice? Compare at the same behavioural boundary. Determine
  whether a disputed restriction is still binding before changing the check.
- What observation or premise would leave the verdict unsupported?
  For instance, an enforced constraint for one writer leaves an unobserved
  path outside that writer's boundary open.

Ground the expected distinction independently of the candidates. Repeated
checks that share the same assumption still depend on that assumption. In a
reader or actor exercise, give the actor the legitimate task and criteria.
Keep expected verdicts outside the prompt and protected from the actor's edits.
Retain the first observations and disclose later changes to the task, artefacts
or method when relying on a retry.

Use [the repair choices below](#diagnose-an-escape-and-retain-useful-protection)
to correct the responsible source when authorised. For an unnecessary or
superseded prescription, use the [decision change path](../../workspace-instruction-correction/references/destination.md#establish-or-change-a-development-decision)
to update the governing source within its authority. Verify the corrected
judgment on the relevant contrast and keep independent protections. If the
evaluator already distinguishes the cases, retain it with its supported scope.
Investigation alone supplies no publication authority.

## Diagnose an escape and retain useful protection

| What the prior evidence missed | Repair to consider |
| --- | --- |
| A relevant test existed but was not run | Repair execution selection, prerequisites or delivery; do not duplicate it. |
| A category or boundary was absent | Extend its coherent family or add a clear independent case. |
| An assertion accepted an incorrect result | Strengthen the expected result or invariant. |
| A fake concealed real dependency behaviour | Repair fidelity or add the missing real-boundary check. |
| A sequence or interaction was absent | Extend state/interaction coverage; preserve a minimal reproducer where useful. |
| The requirement changed or was ambiguous | Resolve the intended behaviour and update coverage accordingly. |

Investigate nearby risks in the same abstraction when useful. An old passing
suite establishes neither completeness nor negligent design; assumptions and
requirements matter. An urgent fix can disclose an unresolved diagnostic gap
without waiting for an exhaustive audit. Never weaken expectations or accept a
new snapshot merely to make the patch green.

Parameterise cases sharing a contract and assertion structure, with independent
case reporting. A dedicated case is often clearer when setup, cause or expected
outcome differs; avoid branching expected-value logic or shared mutable setup
that hides failures. One class may need several representatives. A rare
fuzz-discovered counterexample can deserve a permanent small seed after improving
the generator: the possibility of regeneration is not reliable protection.
Temporary experiments can disappear once durable protection is sufficient or
repeatability has no worthwhile future use.

## Select execution without hiding uncertainty

Price selection and execution together. Running a small fast suite can be
cheaper than spending minutes filtering one-second tests. Broad shared-code,
dependency, build, configuration or platform changes can warrant broader checks.
Incomplete impact maps, including dynamic maps that miss new paths or
environmental dependencies, cannot prove omitted tests irrelevant. Omitting a
test from this run does not justify deleting it.

Recurring execution follows repository authority. Expensive integration, fuzz,
platform or performance checks need an appropriate event or cadence; high
consequence checks may need to gate changes. Do not invent schedules or move
required checks to nightly runs. Reuse evidence only when its actual inputs,
environment and scope still apply, not just because command text is unchanged.

Use bounded discovery for novelty, uncertainty, consequential boundaries or
repeated escapes. A large fixed passing suite does not establish a complete
model. Keep ordinary tests isolated, reproducible and resource-bounded; control
clocks, randomness and external state, retaining useful failure seeds or context.
A flaky result may reveal a product race. Retries cannot erase it; quarantine
must expose lost protection and a responsible recovery path.

## Consolidate without losing protection

Before merging or deleting, identify surviving assertions, input distinctions,
sequences, environmental fidelity and diagnostic value. Similar names, shared
covered lines and long histories of passing do not establish substitutability.
Compare a replacement with the old reproducer or a representative fault when
useful. Independent oracles or environments can justify apparent overlap.

Use coverage to find unexplored code and mutation to challenge assertions, not as
universal success targets; preserve explicit required metrics. Measure runtime
or recurring failure/maintenance cost before making material economic claims.
Prefer simpler setup, cheaper faithful boundaries and reliable tests over hiding
cost behind more workers or looser timeouts. Parallelism can reduce latency
without removing compute or maintenance. No global suite cleanup is implied.

## Research and limits

This is engineering guidance, not a claim that a technique or suite shape is
universally optimal. Read research only for a question that needs it:

- [QuickCheck, Claessen and Hughes (2000)](https://research.chalmers.se/en/publication/237427)
  introduces executable properties and custom generators, including pitfalls.
- [NIST SP 800-142 (2010)](https://csrc.nist.gov/pubs/sp/800/142/final)
  explains combinatorial testing with practical trade-offs and limits.
- [Software Engineering at Google, chapter 13](https://abseil.io/resources/swe-book/html/ch13.html)
  discusses the applicability and fidelity of test doubles; its organisational
  suite proportions are not portable requirements.
- [Rothermel et al. (1999)](https://digitalcommons.unl.edu/csetechreports/82/)
  found that suite reduction could substantially compromise fault detection in
  their experiments. Apparent redundancy alone is insufficient.

The [consolidated design and bibliography](https://github.com/rickardvh/agentic-workspace/issues/3930)
also covers input selection, oracle problems, mutation, coverage, regression
selection and flaky-test diagnosis. Those studies keep their original contexts;
they supply no universal quotas, ratios or guarantees.
