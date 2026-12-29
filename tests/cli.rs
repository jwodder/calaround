use assert_cmd::Command;

#[test]
fn year_boundary() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("2026-12-29")
        .assert()
        .success()
        .stdout(concat!(
            "      Su Mo Tu We Th Fr Sa\n",
            "      ────────────────────\n",
            "2026   6  7  8  9 10 11 12  December\n",
            "                          \n",
            "      13 14 15 16 17 18 19\n",
            "                          \n",
            "      20 21 22 23 24 25 26\n",
            "                    ┌─────\n",
            "      27 28 29 30 31│ 1  2  January\n",
            "      ──────────────┘     \n",
            "2027   3  4  5  6  7  8  9\n",
            "                          \n",
            "      10 11 12 13 14 15 16\n",
            "                          \n",
            "      17 18 19 20 21 22 23\n",
        ));
}
