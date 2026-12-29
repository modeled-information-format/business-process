//! Splits that close, and splits that do not.

#[cfg(test)]
mod splits {
    use business_process_core::{Flow, Gateway, Step, check_splits};

    /// A flow from links such as `s>d d>a`. `s` is the start, and a name with `e` first is an
    /// end. The gateways are given by name: `d=+` splits, `j=+)` joins. The kinds are `x`
    /// exclusive, `+` parallel, and `o` inclusive.
    fn flow(links: &str, gateways: &str) -> Flow {
        let mut flow = Flow::default();
        for link in links.split(' ') {
            let (from, to) = link.split_once('>').unwrap();
            flow.link(from, to);
            for name in [from, to] {
                flow.step(name, step(name, gateways));
            }
        }
        flow
    }

    fn step(name: &str, gateways: &str) -> Step {
        let sign = gateways
            .split(' ')
            .find_map(|g| g.strip_prefix(name)?.strip_prefix('='));
        let kind = |sign: &str| match sign {
            "x" => Gateway::Exclusive,
            "+" => Gateway::Parallel,
            _ => Gateway::Inclusive,
        };
        match sign {
            Some(sign) => sign
                .strip_suffix(')')
                .map_or_else(|| Step::Split(kind(sign)), |s| Step::Join(kind(s))),
            None if name == "s" => Step::Start,
            None if name.starts_with('e') => Step::End,
            None => Step::Work,
        }
    }

    #[track_caller]
    fn closes(links: &str, gateways: &str) {
        assert_eq!(check_splits(&flow(links, gateways)), Vec::<String>::new());
    }

    #[track_caller]
    fn fails(links: &str, gateways: &str, expected: &[&str]) {
        assert_eq!(check_splits(&flow(links, gateways)), expected);
    }

    #[test]
    fn exclusive_branches_may_meet_at_any_step() {
        closes("s>d d>a d>b a>c b>c c>e", "d=x");
        closes("s>d d>a d>b a>j b>j j>e", "d=x j=x)");
    }

    #[test]
    fn exclusive_branches_may_each_have_an_end() {
        closes("s>d d>e1 d>e2", "d=x");
    }

    #[test]
    fn a_parallel_join_after_an_exclusive_split_waits_without_end() {
        let expected = [
            "j can wait for a without end",
            "j can wait for b without end",
        ];
        fails("s>d d>a d>b a>j b>j j>e", "d=x j=+)", &expected);
    }

    #[test]
    fn parallel_branches_close_at_a_parallel_join() {
        closes("s>d d>a d>b a>j b>j j>e", "d=+ j=+)");
        closes(
            "s>d d>f f>a f>b a>k b>k k>j d>c c>j j>e",
            "d=+ f=+ k=+) j=+)",
        );
    }

    #[test]
    fn parallel_branches_may_each_reach_an_end() {
        closes("s>d d>a d>b a>e1 b>e2", "d=+");
        closes("s>d d>a d>b a>e b>e", "d=+");
    }

    #[test]
    fn parallel_branches_that_meet_at_a_step_are_reported() {
        let at_c = ["branches of d meet at c without a join"];
        fails("s>d d>a d>b a>c b>c c>g g>e", "d=+", &at_c);
        let at_j = ["branches of d meet at j without a join"];
        fails("s>d d>a d>b a>j b>j j>e", "d=+ j=x)", &at_j);
    }

    #[test]
    fn a_branch_that_goes_around_its_join_is_reported() {
        let expected = ["branches of d meet at v without a join"];
        fails("s>d d>a d>b a>j j>v b>v v>w w>e", "d=+ j=+)", &expected);
    }

    #[test]
    fn a_branch_that_may_end_early_leaves_its_join_waiting() {
        let expected = ["j can wait for x without end"];
        fails("s>d d>a d>x x>j x>e2 a>j j>e", "d=+ x=x j=+)", &expected);
    }

    #[test]
    fn a_loop_inside_one_branch_closes() {
        closes("s>d d>a a>x x>a x>j d>b b>j j>e", "d=+ x=x j=+)");
        closes("s>a a>x x>f f>a x>e", "x=x");
    }

    #[test]
    fn a_loop_back_to_before_the_split_is_reported() {
        let found = check_splits(&flow("s>a a>d d>b d>c b>x x>a x>j c>j j>e", "d=+ x=x j=+)"));
        assert!(
            found.contains(&"d can start again while one of its branches still runs".to_owned())
        );
    }

    #[test]
    fn an_inclusive_join_waits_only_for_branches_that_were_taken() {
        closes("s>d d>a d>b a>j b>j j>e", "d=o j=o)");
        let expected = [
            "j can wait for a without end",
            "j can wait for b without end",
        ];
        fails("s>d d>a d>b a>j b>j j>e", "d=o j=+)", &expected);
        fails(
            "s>d d>a d>b a>c b>c c>e",
            "d=o",
            &["branches of d meet at c without a join"],
        );
    }

    #[test]
    fn work_with_two_steps_after_it_starts_both() {
        fails(
            "s>a a>b a>c b>c c>e",
            "",
            &["branches of a meet at c without a join"],
        );
    }

    #[test]
    fn a_start_with_two_steps_after_it_starts_both() {
        fails(
            "s>a s>b a>c b>c c>e",
            "",
            &["branches of s meet at c without a join"],
        );
    }

    #[test]
    fn an_exception_takes_the_work_to_its_handler_instead() {
        let branches = |after: &str| {
            let mut flow = flow(&format!("s>d d>a d>b a>j b>j j>e h>{after}"), "d=+ j=+)");
            flow.depart("a", "h");
            check_splits(&flow)
        };
        assert_eq!(branches("a"), Vec::<String>::new());
        assert_eq!(branches("e2"), ["j can wait for a without end"]);
        let mut again = flow("s>a a>e", "");
        again.depart("a", "a");
        assert_eq!(check_splits(&again), Vec::<String>::new());
    }

    #[test]
    fn a_split_behind_an_exception_is_checked() {
        for step in ["s", "a"] {
            let mut flow = flow("s>a a>e h>x x>b x>c b>j c>j j>e", "x=x j=+)");
            flow.depart(step, "h");
            let expected = [
                "j can wait for b without end",
                "j can wait for c without end",
            ];
            assert_eq!(check_splits(&flow), expected, "exception at {step}");
        }
    }

    #[test]
    fn exceptions_that_change_nothing_do_not_make_a_process_too_large() {
        let branches: Vec<String> = (0..30)
            .map(|i| format!("d>a{i} a{i}>j h{i}>a{i}"))
            .collect();
        let mut flow = flow(&format!("s>d {} j>e", branches.join(" ")), "d=+ j=+)");
        for i in 0..30 {
            flow.depart(&format!("a{i}"), &format!("h{i}"));
        }
        assert_eq!(check_splits(&flow), Vec::<String>::new());
    }

    #[test]
    fn an_exception_that_skips_to_the_next_step_is_no_second_branch() {
        let mut flow = flow("s>a a>b b>e h>b", "");
        flow.depart("a", "h");
        assert_eq!(check_splits(&flow), Vec::<String>::new());
    }

    #[test]
    fn a_join_that_waits_for_its_own_exception_is_reported() {
        let mut flow = flow("s>d d>a d>b a>j b>j j>e h>j", "d=+ j=+)");
        flow.depart("j", "h");
        assert_eq!(check_splits(&flow), ["j can wait for h without end"]);
    }

    #[test]
    fn an_exception_can_be_the_way_out_of_a_loop() {
        let mut flow = flow("s>a a>b b>a h>e", "");
        flow.depart("a", "h");
        assert_eq!(check_splits(&flow), Vec::<String>::new());
    }

    #[test]
    fn a_loop_with_no_way_out_is_reported() {
        fails("s>a a>b b>a", "", &["no way leads to an end from a, b, s"]);
    }

    #[test]
    fn long_parallel_work_is_checked_quickly() {
        let branches: Vec<String> = (0..40)
            .map(|i| format!("d>a{i} a{i}>b{i} b{i}>j"))
            .collect();
        closes(&format!("s>d {} j>e", branches.join(" ")), "d=+ j=+)");
    }

    #[test]
    fn a_process_that_is_too_large_to_check_is_reported() {
        let expected = ["has more than 20000 states of parallel work, too many to check"];
        let many: Vec<String> = (0..18)
            .map(|i| format!("d>x{i} x{i}>a{i} x{i}>b{i} a{i}>j b{i}>j"))
            .collect();
        let kinds: Vec<String> = (0..18).map(|i| format!("x{i}=x")).collect();
        let kinds = format!("d=+ {} j=+)", kinds.join(" "));
        fails(&format!("s>d {} j>e", many.join(" ")), &kinds, &expected);
        let two: Vec<String> = (0..12)
            .map(|i| format!("p>a{i} a{i}>j q>b{i} b{i}>j"))
            .collect();
        let links = format!("s>d d>p d>q {} j>e", two.join(" "));
        fails(&links, "d=+ p=o q=o j=o)", &expected);
        let expected = ["d has more than 12 branches, too many to check"];
        let wide: Vec<String> = (0..13).map(|i| format!("d>a{i} a{i}>j")).collect();
        fails(
            &format!("s>d {} j>e", wide.join(" ")),
            "d=o j=o)",
            &expected,
        );
    }

    #[test]
    fn a_link_of_an_unknown_step_is_left_out() {
        let mut flow = flow("s>e", "");
        flow.link("e", "nowhere");
        assert!(check_splits(&flow).is_empty());
    }
}
