use workdir::Workdir;

#[test]
fn sample_seed_with_index_is_reproducible() {
    let rows: Vec<Vec<String>> =
        (0..100).map(|i| vec![i.to_string()]).collect();
    let wrk = Workdir::new("sample_seed_with_index");
    wrk.create_indexed("in.csv", rows);

    let mut first = wrk.command("sample");
    first.args(&["--seed", "7", "--no-headers", "5", "in.csv"]);
    let a: Vec<Vec<String>> = wrk.read_stdout(&mut first);

    let mut second = wrk.command("sample");
    second.args(&["--seed", "7", "--no-headers", "5", "in.csv"]);
    let b: Vec<Vec<String>> = wrk.read_stdout(&mut second);

    assert_eq!(a, b);
    assert_eq!(a.len(), 5);
}
