# Mutation score (citation checks)

Measured locally on 2026-12-13 UTC at [ea445836f91e3465e3cd88d41ced25ff6d0e473f](https://github.com/ryanduguid/australian-accounting-skills/commit/ea445836f91e3465e3cd88d41ced25ff6d0e473f) · [tools/accounting-skills/src/citations.rs](https://github.com/ryanduguid/australian-accounting-skills/blob/ea445836f91e3465e3cd88d41ced25ff6d0e473f/tools/accounting-skills/src/citations.rs).

**29.0%** from 93 caught, 226 missed and 1 timed out. Excluded for compilation errors in the mutated source · 28.

Selected tests passed in both the clean run and the baseline · 4.

| Mutation | Outcome |
| --- | --- |
| `src/citations.rs:356:5: replace state_index_copy -> Result<Option<(&'static str, Key)>> with Ok(None)` | MissedMutant |
| `src/citations.rs:356:5: replace state_index_copy -> Result<Option<(&'static str, Key)>> with Ok(Some(("", Default::default())))` | MissedMutant |
| `src/citations.rs:356:5: replace state_index_copy -> Result<Option<(&'static str, Key)>> with Ok(Some(("xyzzy", Default::default())))` | MissedMutant |
| `src/citations.rs:360:34: replace match guard NUMBERED_STATE_ACT.is_match(document)? with true in state_index_copy` | MissedMutant |
| `src/citations.rs:360:34: replace match guard NUMBERED_STATE_ACT.is_match(document)? with false in state_index_copy` | MissedMutant |
| `src/citations.rs:361:18: replace match guard ACT_REGISTER_NUMBER.is_match(document)? with true in state_index_copy` | MissedMutant |
| `src/citations.rs:361:18: replace match guard ACT_REGISTER_NUMBER.is_match(document)? with false in state_index_copy` | MissedMutant |
| `src/citations.rs:362:18: replace match guard STATE_ACT_SLUG.is_match(document)? with true in state_index_copy` | MissedMutant |
| `src/citations.rs:362:18: replace match guard STATE_ACT_SLUG.is_match(document)? with false in state_index_copy` | MissedMutant |
| `src/citations.rs:363:17: replace match guard STATE_ACT_SLUG.is_match(document)? with true in state_index_copy` | MissedMutant |
| `src/citations.rs:363:17: replace match guard STATE_ACT_SLUG.is_match(document)? with false in state_index_copy` | MissedMutant |
| `src/citations.rs:364:17: replace match guard STATE_ACT_SLUG.is_match(document)? with true in state_index_copy` | MissedMutant |
| `src/citations.rs:364:17: replace match guard STATE_ACT_SLUG.is_match(document)? with false in state_index_copy` | MissedMutant |
| `src/citations.rs:367:17: replace match guard WA_REGISTER_NUMBER.is_match(document)? with true in state_index_copy` | MissedMutant |
| `src/citations.rs:367:17: replace match guard WA_REGISTER_NUMBER.is_match(document)? with false in state_index_copy` | MissedMutant |
| `src/citations.rs:377:5: replace section_index -> Result<SectionIndex> with Ok(Default::default())` | Unviable |
| `src/citations.rs:389:16: delete ! in section_index` | MissedMutant |
| `src/citations.rs:399:29: delete ! in section_index` | MissedMutant |
| `src/citations.rs:421:13: replace \|\| with && in section_index` | MissedMutant |
| `src/citations.rs:420:13: replace \|\| with && in section_index` | MissedMutant |
| `src/citations.rs:419:24: replace != with == in section_index` | MissedMutant |
| `src/citations.rs:425:17: replace == with != in section_index` | MissedMutant |
| `src/citations.rs:431:9: replace \|\| with && in section_index` | MissedMutant |
| `src/citations.rs:430:21: replace != with == in section_index` | MissedMutant |
| `src/citations.rs:431:12: delete ! in section_index` | MissedMutant |
| `src/citations.rs:440:25: replace != with == in section_index` | MissedMutant |
| `src/citations.rs:463:5: replace section_indexes -> Result<(Vec<SectionIndex>, Vec<Exception>)> with Ok((vec![], vec![]))` | MissedMutant |
| `src/citations.rs:463:5: replace section_indexes -> Result<(Vec<SectionIndex>, Vec<Exception>)> with Ok((vec![], vec![Default::default()]))` | Unviable |
| `src/citations.rs:463:5: replace section_indexes -> Result<(Vec<SectionIndex>, Vec<Exception>)> with Ok((vec![Default::default()], vec![]))` | Unviable |
| `src/citations.rs:463:5: replace section_indexes -> Result<(Vec<SectionIndex>, Vec<Exception>)> with Ok((vec![Default::default()], vec![Default::default()]))` | Unviable |
| `src/citations.rs:466:8: delete ! in section_indexes` | MissedMutant |
| `src/citations.rs:475:13: replace && with \|\| in section_indexes` | MissedMutant |
| `src/citations.rs:474:48: replace == with != in section_indexes` | MissedMutant |
| `src/citations.rs:475:33: replace != with == in section_indexes` | MissedMutant |
| `src/citations.rs:485:28: replace \|\| with && in section_indexes` | MissedMutant |
| `src/citations.rs:497:37: replace \|\| with && in section_indexes` | MissedMutant |
| `src/citations.rs:497:40: delete ! in section_indexes` | MissedMutant |
| `src/citations.rs:500:12: delete ! in section_indexes` | MissedMutant |
| `src/citations.rs:500:58: replace == with != in section_indexes` | MissedMutant |
| `src/citations.rs:509:50: replace && with \|\| in section_indexes` | MissedMutant |
| `src/citations.rs:509:35: replace == with != in section_indexes` | MissedMutant |
| `src/citations.rs:509:71: replace == with != in section_indexes` | MissedMutant |
| `src/citations.rs:520:26: replace + with - in section_indexes` | MissedMutant |
| `src/citations.rs:520:26: replace + with * in section_indexes` | MissedMutant |
| `src/citations.rs:530:5: replace captures -> Result<Vec<Captures<'t, str>>> with Ok(vec![])` | CaughtMutant |
| `src/citations.rs:530:5: replace captures -> Result<Vec<Captures<'t, str>>> with Ok(vec![Captures::new()])` | Unviable |
| `src/citations.rs:530:5: replace captures -> Result<Vec<Captures<'t, str>>> with Ok(vec![Captures::from_iter([""])])` | Unviable |
| `src/citations.rs:530:5: replace captures -> Result<Vec<Captures<'t, str>>> with Ok(vec![Captures::new("")])` | Unviable |
| `src/citations.rs:530:5: replace captures -> Result<Vec<Captures<'t, str>>> with Ok(vec![Captures::from("")])` | Unviable |
| `src/citations.rs:530:5: replace captures -> Result<Vec<Captures<'t, str>>> with Ok(vec![Captures::from_iter(["xyzzy"])])` | Unviable |
| `src/citations.rs:530:5: replace captures -> Result<Vec<Captures<'t, str>>> with Ok(vec![Captures::new("xyzzy")])` | Unviable |
| `src/citations.rs:530:5: replace captures -> Result<Vec<Captures<'t, str>>> with Ok(vec![Captures::from("xyzzy")])` | Unviable |
| `src/citations.rs:536:5: replace group -> &'t str with ""` | CaughtMutant |
| `src/citations.rs:536:5: replace group -> &'t str with "xyzzy"` | CaughtMutant |
| `src/citations.rs:540:5: replace span -> (usize, usize) with (0, 0)` | CaughtMutant |
| `src/citations.rs:540:5: replace span -> (usize, usize) with (0, 1)` | CaughtMutant |
| `src/citations.rs:540:5: replace span -> (usize, usize) with (1, 0)` | CaughtMutant |
| `src/citations.rs:540:5: replace span -> (usize, usize) with (1, 1)` | CaughtMutant |
| `src/citations.rs:545:5: replace ruling_key -> String with String::new()` | CaughtMutant |
| `src/citations.rs:545:5: replace ruling_key -> String with "xyzzy".into()` | CaughtMutant |
| `src/citations.rs:554:5: replace rulings -> Result<Vec<(usize, String, String)>> with Ok(vec![])` | CaughtMutant |
| `src/citations.rs:554:5: replace rulings -> Result<Vec<(usize, String, String)>> with Ok(vec![(0, String::new(), String::new())])` | CaughtMutant |
| `src/citations.rs:554:5: replace rulings -> Result<Vec<(usize, String, String)>> with Ok(vec![(0, String::new(), "xyzzy".into())])` | CaughtMutant |
| `src/citations.rs:554:5: replace rulings -> Result<Vec<(usize, String, String)>> with Ok(vec![(0, "xyzzy".into(), String::new())])` | CaughtMutant |
| `src/citations.rs:554:5: replace rulings -> Result<Vec<(usize, String, String)>> with Ok(vec![(0, "xyzzy".into(), "xyzzy".into())])` | CaughtMutant |
| `src/citations.rs:554:5: replace rulings -> Result<Vec<(usize, String, String)>> with Ok(vec![(1, String::new(), String::new())])` | CaughtMutant |
| `src/citations.rs:554:5: replace rulings -> Result<Vec<(usize, String, String)>> with Ok(vec![(1, String::new(), "xyzzy".into())])` | CaughtMutant |
| `src/citations.rs:554:5: replace rulings -> Result<Vec<(usize, String, String)>> with Ok(vec![(1, "xyzzy".into(), String::new())])` | CaughtMutant |
| `src/citations.rs:554:5: replace rulings -> Result<Vec<(usize, String, String)>> with Ok(vec![(1, "xyzzy".into(), "xyzzy".into())])` | CaughtMutant |
| `src/citations.rs:577:5: replace unescape -> String with String::new()` | CaughtMutant |
| `src/citations.rs:577:5: replace unescape -> String with "xyzzy".into()` | CaughtMutant |
| `src/citations.rs:586:5: replace record_rulings -> Result<BTreeSet<String>> with Ok(BTreeSet::new())` | CaughtMutant |
| `src/citations.rs:586:5: replace record_rulings -> Result<BTreeSet<String>> with Ok(BTreeSet::from_iter([String::new()]))` | CaughtMutant |
| `src/citations.rs:586:5: replace record_rulings -> Result<BTreeSet<String>> with Ok(BTreeSet::from_iter(["xyzzy".into()]))` | CaughtMutant |
| `src/citations.rs:590:32: replace == with != in record_rulings` | CaughtMutant |
| `src/citations.rs:597:22: delete ! in record_rulings` | CaughtMutant |
| `src/citations.rs:599:37: replace && with \|\| in record_rulings` | MissedMutant |
| `src/citations.rs:599:32: replace >= with < in record_rulings` | CaughtMutant |
| `src/citations.rs:599:66: replace \|\| with && in record_rulings` | CaughtMutant |
| `src/citations.rs:601:32: replace >= with < in record_rulings` | CaughtMutant |
| `src/citations.rs:626:5: replace previous -> Option<(usize, char)> with None` | CaughtMutant |
| `src/citations.rs:626:5: replace previous -> Option<(usize, char)> with Some((0, Default::default()))` | CaughtMutant |
| `src/citations.rs:626:5: replace previous -> Option<(usize, char)> with Some((1, Default::default()))` | CaughtMutant |
| `src/citations.rs:632:5: replace title_words -> (Vec<&str>, usize) with (vec![], 0)` | CaughtMutant |
| `src/citations.rs:632:5: replace title_words -> (Vec<&str>, usize) with (vec![], 1)` | CaughtMutant |
| `src/citations.rs:632:5: replace title_words -> (Vec<&str>, usize) with (vec![""], 0)` | CaughtMutant |
| `src/citations.rs:632:5: replace title_words -> (Vec<&str>, usize) with (vec![""], 1)` | CaughtMutant |
| `src/citations.rs:632:5: replace title_words -> (Vec<&str>, usize) with (vec!["xyzzy"], 0)` | CaughtMutant |
| `src/citations.rs:632:5: replace title_words -> (Vec<&str>, usize) with (vec!["xyzzy"], 1)` | CaughtMutant |
| `src/citations.rs:642:22: replace == with != in title_words` | CaughtMutant |
| `src/citations.rs:652:44: replace \|\| with && in title_words` | CaughtMutant |
| `src/citations.rs:659:64: replace \|\| with && in title_words` | CaughtMutant |
| `src/citations.rs:669:9: replace && with \|\| in title_words` | CaughtMutant |
| `src/citations.rs:668:16: replace < with == in title_words` | CaughtMutant |
| `src/citations.rs:668:16: replace < with > in title_words` | CaughtMutant |
| `src/citations.rs:668:16: replace < with <= in title_words` | MissedMutant |
| `src/citations.rs:671:13: replace \|\| with && in title_words` | CaughtMutant |
| `src/citations.rs:670:13: replace \|\| with && in title_words` | CaughtMutant |
| `src/citations.rs:673:15: replace += with -= in title_words` | CaughtMutant |
| `src/citations.rs:673:15: replace += with *= in title_words` | CaughtMutant |
| `src/citations.rs:675:19: replace += with -= in title_words` | CaughtMutant |
| `src/citations.rs:675:19: replace += with *= in title_words` | Timeout |
| `src/citations.rs:677:14: replace += with -= in title_words` | CaughtMutant |
| `src/citations.rs:677:14: replace += with *= in title_words` | CaughtMutant |
| `src/citations.rs:686:5: replace full_title -> String with String::new()` | CaughtMutant |
| `src/citations.rs:686:5: replace full_title -> String with "xyzzy".into()` | CaughtMutant |
| `src/citations.rs:689:39: replace == with != in full_title` | CaughtMutant |
| `src/citations.rs:699:9: replace && with \|\| in full_title` | Unviable |
| `src/citations.rs:698:9: replace && with \|\| in full_title` | Unviable |
| `src/citations.rs:697:9: replace && with \|\| in full_title` | Unviable |
| `src/citations.rs:696:9: replace && with \|\| in full_title` | Unviable |
| `src/citations.rs:698:22: replace == with != in full_title` | MissedMutant |
| `src/citations.rs:699:30: replace \|\| with && in full_title` | MissedMutant |
| `src/citations.rs:699:39: replace == with != in full_title` | MissedMutant |
| `src/citations.rs:719:5: replace register_copy -> Result<Option<RegisterCopy>> with Ok(None)` | MissedMutant |
| `src/citations.rs:719:5: replace register_copy -> Result<Option<RegisterCopy>> with Ok(Some(Default::default()))` | Unviable |
| `src/citations.rs:721:43: replace && with \|\| in register_copy` | MissedMutant |
| `src/citations.rs:721:36: replace == with != in register_copy` | MissedMutant |
| `src/citations.rs:721:63: replace == with != in register_copy` | MissedMutant |
| `src/citations.rs:741:40: replace - with + in register_copy` | MissedMutant |
| `src/citations.rs:741:40: replace - with / in register_copy` | MissedMutant |
| `src/citations.rs:745:36: replace && with \|\| in register_copy` | MissedMutant |
| `src/citations.rs:745:28: replace == with != in register_copy` | MissedMutant |
| `src/citations.rs:779:5: replace state_place -> &'static str with ""` | MissedMutant |
| `src/citations.rs:779:5: replace state_place -> &'static str with "xyzzy"` | MissedMutant |
| `src/citations.rs:780:9: delete match arm "nsw" in state_place` | MissedMutant |
| `src/citations.rs:781:9: delete match arm "qld" in state_place` | MissedMutant |
| `src/citations.rs:782:9: delete match arm "vic" in state_place` | MissedMutant |
| `src/citations.rs:783:9: delete match arm "sa" in state_place` | MissedMutant |
| `src/citations.rs:784:9: delete match arm "wa" in state_place` | MissedMutant |
| `src/citations.rs:785:9: delete match arm "tas" in state_place` | MissedMutant |
| `src/citations.rs:786:9: delete match arm "act" in state_place` | MissedMutant |
| `src/citations.rs:794:5: replace copy_keys -> Option<BTreeSet<Key>> with None` | MissedMutant |
| `src/citations.rs:794:5: replace copy_keys -> Option<BTreeSet<Key>> with Some(BTreeSet::new())` | MissedMutant |
| `src/citations.rs:794:5: replace copy_keys -> Option<BTreeSet<Key>> with Some(BTreeSet::from_iter([Default::default()]))` | MissedMutant |
| `src/citations.rs:797:32: replace != with == in copy_keys` | MissedMutant |
| `src/citations.rs:797:49: replace == with != in copy_keys` | MissedMutant |
| `src/citations.rs:802:53: replace && with \|\| in copy_keys` | MissedMutant |
| `src/citations.rs:802:30: replace && with \|\| in copy_keys` | MissedMutant |
| `src/citations.rs:802:43: replace == with != in copy_keys` | MissedMutant |
| `src/citations.rs:802:61: replace < with == in copy_keys` | MissedMutant |
| `src/citations.rs:802:61: replace < with > in copy_keys` | MissedMutant |
| `src/citations.rs:802:61: replace < with <= in copy_keys` | MissedMutant |
| `src/citations.rs:803:30: replace && with \|\| in copy_keys` | MissedMutant |
| `src/citations.rs:803:22: replace != with == in copy_keys` | MissedMutant |
| `src/citations.rs:803:33: delete ! in copy_keys` | MissedMutant |
| `src/citations.rs:807:26: replace && with \|\| in copy_keys` | MissedMutant |
| `src/citations.rs:807:8: delete ! in copy_keys` | MissedMutant |
| `src/citations.rs:807:35: replace != with == in copy_keys` | MissedMutant |
| `src/citations.rs:824:5: replace anchors -> Result<Vec<Anchor>> with Ok(vec![])` | CaughtMutant |
| `src/citations.rs:824:5: replace anchors -> Result<Vec<Anchor>> with Ok(vec![Default::default()])` | Unviable |
| `src/citations.rs:854:12: delete ! in anchors` | CaughtMutant |
| `src/citations.rs:877:64: replace + with - in anchors` | MissedMutant |
| `src/citations.rs:877:64: replace + with * in anchors` | MissedMutant |
| `src/citations.rs:877:89: replace - with + in anchors` | MissedMutant |
| `src/citations.rs:877:89: replace - with / in anchors` | MissedMutant |
| `src/citations.rs:881:48: replace + with - in anchors` | MissedMutant |
| `src/citations.rs:881:48: replace + with * in anchors` | MissedMutant |
| `src/citations.rs:888:13: replace && with \|\| in anchors` | Unviable |
| `src/citations.rs:898:5: replace title -> String with String::new()` | MissedMutant |
| `src/citations.rs:898:5: replace title -> String with "xyzzy".into()` | MissedMutant |
| `src/citations.rs:899:33: replace == with != in title` | MissedMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with None` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec![], "", ""))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec![], "", "xyzzy"))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec![], "xyzzy", ""))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec![], "xyzzy", "xyzzy"))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec![""], "", ""))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec![""], "", "xyzzy"))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec![""], "xyzzy", ""))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec![""], "xyzzy", "xyzzy"))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec!["xyzzy"], "", ""))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec!["xyzzy"], "", "xyzzy"))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec!["xyzzy"], "xyzzy", ""))` | CaughtMutant |
| `src/citations.rs:904:5: replace title_parts -> Option<(Vec<&str>, &str, &str)> with Some((vec!["xyzzy"], "xyzzy", "xyzzy"))` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec![], "", "")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec![], "", "xyzzy")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec![], "xyzzy", "")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec![], "xyzzy", "xyzzy")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec![""], "", "")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec![""], "", "xyzzy")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec![""], "xyzzy", "")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec![""], "xyzzy", "xyzzy")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec!["xyzzy"], "", "")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec!["xyzzy"], "", "xyzzy")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec!["xyzzy"], "xyzzy", "")]` | CaughtMutant |
| `src/citations.rs:913:5: replace titles -> Vec<(Vec<&str>, &str, &str)> with vec![(vec!["xyzzy"], "xyzzy", "xyzzy")]` | CaughtMutant |
| `src/citations.rs:914:35: replace == with != in titles` | CaughtMutant |
| `src/citations.rs:925:5: replace same_instrument -> bool with true` | CaughtMutant |
| `src/citations.rs:925:5: replace same_instrument -> bool with false` | CaughtMutant |
| `src/citations.rs:927:41: replace == with != in same_instrument` | CaughtMutant |
| `src/citations.rs:933:44: replace \|\| with && in same_instrument` | MissedMutant |
| `src/citations.rs:933:24: replace \|\| with && in same_instrument` | MissedMutant |
| `src/citations.rs:933:47: delete ! in same_instrument` | MissedMutant |
| `src/citations.rs:935:8: delete ! in same_instrument` | CaughtMutant |
| `src/citations.rs:941:48: replace <= with > in same_instrument` | MissedMutant |
| `src/citations.rs:949:17: replace && with \|\| in same_instrument` | CaughtMutant |
| `src/citations.rs:948:17: replace && with \|\| in same_instrument` | CaughtMutant |
| `src/citations.rs:947:17: replace && with \|\| in same_instrument` | CaughtMutant |
| `src/citations.rs:946:18: replace == with != in same_instrument` | CaughtMutant |
| `src/citations.rs:947:64: replace \|\| with && in same_instrument` | MissedMutant |
| `src/citations.rs:947:38: replace \|\| with && in same_instrument` | CaughtMutant |
| `src/citations.rs:947:73: replace == with != in same_instrument` | CaughtMutant |
| `src/citations.rs:948:32: replace >= with < in same_instrument` | CaughtMutant |
| `src/citations.rs:955:5: replace section_numbers -> Vec<String> with vec![]` | MissedMutant |
| `src/citations.rs:955:5: replace section_numbers -> Vec<String> with vec![String::new()]` | MissedMutant |
| `src/citations.rs:955:5: replace section_numbers -> Vec<String> with vec!["xyzzy".into()]` | MissedMutant |
| `src/citations.rs:972:5: replace markdown_files -> Result<()> with Ok(())` | MissedMutant |
| `src/citations.rs:980:34: replace && with \|\| in markdown_files` | MissedMutant |
| `src/citations.rs:980:76: replace == with != in markdown_files` | MissedMutant |
| `src/citations.rs:1004:5: replace record_instrument -> Result<Option<BTreeSet<Key>>> with Ok(None)` | MissedMutant |
| `src/citations.rs:1004:5: replace record_instrument -> Result<Option<BTreeSet<Key>>> with Ok(Some(BTreeSet::new()))` | MissedMutant |
| `src/citations.rs:1004:5: replace record_instrument -> Result<Option<BTreeSet<Key>>> with Ok(Some(BTreeSet::from_iter([Default::default()])))` | MissedMutant |
| `src/citations.rs:1017:33: replace match guard keys.is_empty() \|\| same_instrument(&copied, &keys) with true in record_instrument` | MissedMutant |
| `src/citations.rs:1017:33: replace match guard keys.is_empty() \|\| same_instrument(&copied, &keys) with false in record_instrument` | MissedMutant |
| `src/citations.rs:1017:49: replace \|\| with && in record_instrument` | MissedMutant |
| `src/citations.rs:1024:16: replace && with \|\| in record_instrument` | MissedMutant |
| `src/citations.rs:1024:19: delete ! in record_instrument` | MissedMutant |
| `src/citations.rs:1028:5: replace records -> Result<Records> with Ok(Default::default())` | MissedMutant |
| `src/citations.rs:1079:5: replace contradiction -> Option<String> with None` | MissedMutant |
| `src/citations.rs:1079:5: replace contradiction -> Option<String> with Some(String::new())` | MissedMutant |
| `src/citations.rs:1079:5: replace contradiction -> Option<String> with Some("xyzzy".into())` | MissedMutant |
| `src/citations.rs:1081:39: replace == with != in contradiction` | MissedMutant |
| `src/citations.rs:1100:17: replace != with == in contradiction` | MissedMutant |
| `src/citations.rs:1100:20: delete ! in contradiction` | MissedMutant |
| `src/citations.rs:1122:9: replace Block::line -> usize with 0` | MissedMutant |
| `src/citations.rs:1122:9: replace Block::line -> usize with 1` | MissedMutant |
| `src/citations.rs:1122:78: replace - with + in Block::line` | MissedMutant |
| `src/citations.rs:1122:78: replace - with / in Block::line` | MissedMutant |
| `src/citations.rs:1122:67: replace <= with > in Block::line` | MissedMutant |
| `src/citations.rs:1127:5: replace blocks -> Result<Vec<Block>> with Ok(vec![])` | MissedMutant |
| `src/citations.rs:1127:5: replace blocks -> Result<Vec<Block>> with Ok(vec![Default::default()])` | Unviable |
| `src/citations.rs:1138:13: replace \|\| with && in blocks` | MissedMutant |
| `src/citations.rs:1140:28: replace match guard open && !opens with true in blocks` | MissedMutant |
| `src/citations.rs:1140:28: replace match guard open && !opens with false in blocks` | MissedMutant |
| `src/citations.rs:1140:33: replace && with \|\| in blocks` | MissedMutant |
| `src/citations.rs:1140:36: delete ! in blocks` | MissedMutant |
| `src/citations.rs:1142:59: replace + with - in blocks` | MissedMutant |
| `src/citations.rs:1142:59: replace + with * in blocks` | MissedMutant |
| `src/citations.rs:1150:16: delete ! in blocks` | MissedMutant |
| `src/citations.rs:1158:5: replace sentences -> Result<Vec<Range<usize>>> with Ok(vec![])` | MissedMutant |
| `src/citations.rs:1158:5: replace sentences -> Result<Vec<Range<usize>>> with Ok(vec![Range::new()])` | Unviable |
| `src/citations.rs:1158:5: replace sentences -> Result<Vec<Range<usize>>> with Ok(vec![Range::from_iter([0])])` | Unviable |
| `src/citations.rs:1158:5: replace sentences -> Result<Vec<Range<usize>>> with Ok(vec![Range::new(0)])` | Unviable |
| `src/citations.rs:1158:5: replace sentences -> Result<Vec<Range<usize>>> with Ok(vec![Range::from(0)])` | Unviable |
| `src/citations.rs:1158:5: replace sentences -> Result<Vec<Range<usize>>> with Ok(vec![Range::from_iter([1])])` | Unviable |
| `src/citations.rs:1158:5: replace sentences -> Result<Vec<Range<usize>>> with Ok(vec![Range::new(1)])` | Unviable |
| `src/citations.rs:1158:5: replace sentences -> Result<Vec<Range<usize>>> with Ok(vec![Range::from(1)])` | Unviable |
| `src/citations.rs:1164:13: replace && with \|\| in sentences` | MissedMutant |
| `src/citations.rs:1165:17: replace \|\| with && in sentences` | MissedMutant |
| `src/citations.rs:1164:68: replace + with - in sentences` | MissedMutant |
| `src/citations.rs:1164:68: replace + with * in sentences` | MissedMutant |
| `src/citations.rs:1166:21: replace && with \|\| in sentences` | MissedMutant |
| `src/citations.rs:1178:5: replace same_anchor -> bool with true` | MissedMutant |
| `src/citations.rs:1178:5: replace same_anchor -> bool with false` | MissedMutant |
| `src/citations.rs:1179:9: delete match arm (Some(one), Some(other)) in same_anchor` | MissedMutant |
| `src/citations.rs:1180:9: delete match arm (None, None) in same_anchor` | MissedMutant |
| `src/citations.rs:1196:5: replace owners -> Result<Vec<std::result::Result<usize, String>>> with Ok(vec![])` | MissedMutant |
| `src/citations.rs:1196:5: replace owners -> Result<Vec<std::result::Result<usize, String>>> with Ok(vec![Ok(0)])` | MissedMutant |
| `src/citations.rs:1196:5: replace owners -> Result<Vec<std::result::Result<usize, String>>> with Ok(vec![Ok(1)])` | MissedMutant |
| `src/citations.rs:1201:27: replace match guard FOLLOWING_GAP.is_match(&sentence[end..named[next].start])? with true in owners` | MissedMutant |
| `src/citations.rs:1201:27: replace match guard FOLLOWING_GAP.is_match(&sentence[end..named[next].start])? with false in owners` | MissedMutant |
| `src/citations.rs:1200:75: replace >= with < in owners` | MissedMutant |
| `src/citations.rs:1210:27: replace match guard PRECEDING_GAP.is_match(&sentence[named[last].end..start])? with true in owners` | MissedMutant |
| `src/citations.rs:1210:27: replace match guard PRECEDING_GAP.is_match(&sentence[named[last].end..start])? with false in owners` | MissedMutant |
| `src/citations.rs:1209:74: replace <= with > in owners` | MissedMutant |
| `src/citations.rs:1231:17: replace \|\| with && in owners` | MissedMutant |
| `src/citations.rs:1230:17: replace \|\| with && in owners` | MissedMutant |
| `src/citations.rs:1235:64: replace && with \|\| in owners` | MissedMutant |
| `src/citations.rs:1235:51: delete ! in owners` | MissedMutant |
| `src/citations.rs:1235:67: delete ! in owners` | MissedMutant |
| `src/citations.rs:1236:12: delete ! in owners` | MissedMutant |
| `src/citations.rs:1248:16: replace match guard !amending[*first] && (0..named.len()) .filter(\|&index\| tied[index]) .all(\|index\| same_anchor(&named[index], &named[*first])) with true in owners` | MissedMutant |
| `src/citations.rs:1248:16: replace match guard !amending[*first] && (0..named.len()) .filter(\|&index\| tied[index]) .all(\|index\| same_anchor(&named[index], &named[*first])) with false in owners` | MissedMutant |
| `src/citations.rs:1249:17: replace && with \|\| in owners` | MissedMutant |
| `src/citations.rs:1248:16: delete ! in owners` | MissedMutant |
| `src/citations.rs:1258:9: delete match arm ([], Some(first)) in owners` | MissedMutant |
| `src/citations.rs:1262:9: delete match arm ([], None) in owners` | MissedMutant |
| `src/citations.rs:1263:9: delete match arm ([only], _) in owners` | MissedMutant |
| `src/citations.rs:1259:23: replace match guard tied.contains(&true) with true in owners` | MissedMutant |
| `src/citations.rs:1259:23: replace match guard tied.contains(&true) with false in owners` | MissedMutant |
| `src/citations.rs:1283:5: replace check -> Result<Report> with Ok(Default::default())` | MissedMutant |
| `src/citations.rs:1319:36: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1319:36: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1321:49: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1321:49: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1340:33: replace && with \|\| in check` | MissedMutant |
| `src/citations.rs:1339:33: replace && with \|\| in check` | MissedMutant |
| `src/citations.rs:1338:35: replace == with != in check` | MissedMutant |
| `src/citations.rs:1339:40: replace <= with > in check` | MissedMutant |
| `src/citations.rs:1342:72: replace && with \|\| in check` | MissedMutant |
| `src/citations.rs:1342:64: replace < with == in check` | MissedMutant |
| `src/citations.rs:1342:64: replace < with > in check` | MissedMutant |
| `src/citations.rs:1342:64: replace < with <= in check` | MissedMutant |
| `src/citations.rs:1342:86: replace == with != in check` | MissedMutant |
| `src/citations.rs:1347:56: replace && with \|\| in check` | MissedMutant |
| `src/citations.rs:1347:28: delete ! in check` | MissedMutant |
| `src/citations.rs:1347:59: delete ! in check` | MissedMutant |
| `src/citations.rs:1369:45: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1369:45: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1371:53: replace + with - in check` | MissedMutant |
| `src/citations.rs:1371:53: replace + with * in check` | MissedMutant |
| `src/citations.rs:1374:62: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1374:62: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1383:41: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1383:41: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1385:61: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1385:61: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1394:33: replace && with \|\| in check` | MissedMutant |
| `src/citations.rs:1393:48: delete ! in check` | MissedMutant |
| `src/citations.rs:1395:68: replace && with \|\| in check` | MissedMutant |
| `src/citations.rs:1397:62: replace \|\| with && in check` | MissedMutant |
| `src/citations.rs:1398:55: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1398:55: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1399:45: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1399:45: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1403:41: replace && with \|\| in check` | MissedMutant |
| `src/citations.rs:1402:59: replace == with != in check` | MissedMutant |
| `src/citations.rs:1403:62: replace == with != in check` | MissedMutant |
| `src/citations.rs:1407:58: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1407:58: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1408:48: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1408:48: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1410:56: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1410:56: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1411:46: replace += with -= in check` | MissedMutant |
| `src/citations.rs:1411:46: replace += with *= in check` | MissedMutant |
| `src/citations.rs:1436:59: delete ! in check` | MissedMutant |
| `src/citations.rs:1449:5: replace render -> String with String::new()` | MissedMutant |
| `src/citations.rs:1449:5: replace render -> String with "xyzzy".into()` | MissedMutant |
| `src/citations.rs:1456:10: replace + with - in render` | Unviable |
| `src/citations.rs:1456:10: replace + with * in render` | Unviable |
| `src/citations.rs:1461:5: replace summary -> String with String::new()` | MissedMutant |
| `src/citations.rs:1461:5: replace summary -> String with "xyzzy".into()` | MissedMutant |
| `src/citations.rs:1469:56: replace == with != in summary` | MissedMutant |
| `src/citations.rs:1469:41: replace + with - in summary` | MissedMutant |
| `src/citations.rs:1469:41: replace + with * in summary` | MissedMutant |
| `src/citations.rs:1469:24: replace + with - in summary` | MissedMutant |
| `src/citations.rs:1469:24: replace + with * in summary` | MissedMutant |
| `src/citations.rs:1478:32: replace + with - in summary` | MissedMutant |
| `src/citations.rs:1478:32: replace + with * in summary` | MissedMutant |
| `src/citations.rs:1479:44: replace + with - in summary` | MissedMutant |
| `src/citations.rs:1479:44: replace + with * in summary` | MissedMutant |
| `src/citations.rs:1501:5: replace cli -> Result<u8> with Ok(0)` | MissedMutant |
| `src/citations.rs:1501:5: replace cli -> Result<u8> with Ok(1)` | MissedMutant |
| `src/citations.rs:1505:13: delete match arm Some("--root") in cli` | MissedMutant |
| `src/citations.rs:1508:39: delete ! in cli` | MissedMutant |

Rust mutation score v1 uses 100 × caught / (caught + missed + timed out), rounded down to one decimal place. No viable mutants gives N/A. Only the named production file is in scope. No extra exclusions.

## Reproduce the measurement

Use a disposable checkout of the measured commit on Linux x86-64 with Rust 1.100.1 and cargo-mutants 27.1.0. The run used default features and offline dependencies. The command temporarily changes the selected source file.

~~~sh
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_TERM_COLOR=never RUST_TEST_THREADS=1
cd tools/accounting-skills
cargo test --locked -p accounting-skills --lib citations::tests::
cargo mutants --no-config --no-shuffle --package accounting-skills --file src/citations.rs --cargo-arg=--locked --cargo-arg=--lib --cargo-test-arg=citations::tests:: --in-place --timeout 90
~~~

## Updates

This is the last verified result for the scope above. To refresh it, run the manual mutation workflow on the default branch, check the evidence and submit the report and badge together for review. A failed run leaves the last verified result in place.
