use assert_cmd::Command;

#[test]
fn year_boundary() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("2026-12-29")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ────────────────────\n",
            " 2026   6  7  8  9 10 11 12  December\n",
            "                           \n",
            "       13 14 15 16 17 18 19\n",
            "                           \n",
            "       20 21 22 23 24 25 26\n",
            "                     ┌─────\n",
            "       27 28 29 30 31│ 1  2  January\n",
            "       ──────────────┘     \n",
            " 2027   3  4  5  6  7  8  9\n",
            "                           \n",
            "       10 11 12 13 14 15 16\n",
            "                           \n",
            "       17 18 19 20 21 22 23\n",
        ));
}

#[test]
fn year_boundary_ansi() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("2026-12-29")
        .env("CLICOLOR_FORCE", "1")
        .assert()
        .success()
        .stdout(concat!(
            "       \x1b[1mSu Mo Tu We Th Fr Sa\x1b[0m\n",
            "       ────────────────────\n",
            "\x1b[1m 2026\x1b[0m   6  7  8  9 10 11 12  \x1b[1mDecember\x1b[0m\n",
            "                           \n",
            "       13 14 15 16 17 18 19\n",
            "                           \n",
            "       20 21 22 23 24 25 26\n",
            "                     ┌─────\n",
            "       27 28 \x1b[7m29\x1b[0m 30 31│ 1  2  \x1b[1mJanuary\x1b[0m\n",
            "       ──────────────┘     \n",
            "\x1b[1m 2027\x1b[0m   3  4  5  6  7  8  9\n",
            "                           \n",
            "       10 11 12 13 14 15 16\n",
            "                           \n",
            "       17 18 19 20 21 22 23\n",
        ));
}

#[test]
fn month_starts_sunday() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("2026-11-05")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ────────────────────\n",
            " 2026  11 12 13 14 15 16 17  October\n",
            "                           \n",
            "       18 19 20 21 22 23 24\n",
            "                           \n",
            "       25 26 27 28 29 30 31\n",
            "       ────────────────────\n",
            "        1  2  3  4  5  6  7  November\n",
            "                           \n",
            "        8  9 10 11 12 13 14\n",
            "                           \n",
            "       15 16 17 18 19 20 21\n",
            "                           \n",
            "       22 23 24 25 26 27 28\n",
        ));
}

#[test]
fn month_starts_sunday_ansi() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("2026-11-05")
        .env("CLICOLOR_FORCE", "1")
        .assert()
        .success()
        .stdout(concat!(
            "       \x1b[1mSu Mo Tu We Th Fr Sa\x1b[0m\n",
            "       ────────────────────\n",
            "\x1b[1m 2026\x1b[0m  11 12 13 14 15 16 17  \x1b[1mOctober\x1b[0m\n",
            "                           \n",
            "       18 19 20 21 22 23 24\n",
            "                           \n",
            "       25 26 27 28 29 30 31\n",
            "       ────────────────────\n",
            "        1  2  3  4 \x1b[7m 5\x1b[0m  6  7  \x1b[1mNovember\x1b[0m\n",
            "                           \n",
            "        8  9 10 11 12 13 14\n",
            "                           \n",
            "       15 16 17 18 19 20 21\n",
            "                           \n",
            "       22 23 24 25 26 27 28\n",
        ));
}

#[test]
fn month_start_in_first_week() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("2026-10-20")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ───────────┬────────\n",
            " 2026  27 28 29 30│ 1  2  3  October\n",
            "       ───────────┘        \n",
            "        4  5  6  7  8  9 10\n",
            "                           \n",
            "       11 12 13 14 15 16 17\n",
            "                           \n",
            "       18 19 20 21 22 23 24\n",
            "                           \n",
            "       25 26 27 28 29 30 31\n",
            "       ────────────────────\n",
            "        1  2  3  4  5  6  7  November\n",
            "                           \n",
            "        8  9 10 11 12 13 14\n",
        ));
}

#[test]
fn month_start_in_first_week_ansi() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("2026-10-20")
        .env("CLICOLOR_FORCE", "1")
        .assert()
        .success()
        .stdout(concat!(
            "       \x1b[1mSu Mo Tu We Th Fr Sa\x1b[0m\n",
            "       ───────────┬────────\n",
            "\x1b[1m 2026\x1b[0m  27 28 29 30│ 1  2  3  \x1b[1mOctober\x1b[0m\n",
            "       ───────────┘        \n",
            "        4  5  6  7  8  9 10\n",
            "                           \n",
            "       11 12 13 14 15 16 17\n",
            "                           \n",
            "       18 19 \x1b[7m20\x1b[0m 21 22 23 24\n",
            "                           \n",
            "       25 26 27 28 29 30 31\n",
            "       ────────────────────\n",
            "        1  2  3  4  5  6  7  \x1b[1mNovember\x1b[0m\n",
            "                           \n",
            "        8  9 10 11 12 13 14\n",
        ));
}

#[test]
fn beginning_of_time() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("--")
        .arg("-009999-01-01")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ──┬─────────────────\n",
            "-9999    │ 1  2  3  4  5  6  January\n",
            "       ──┘                 \n",
            "        7  8  9 10 11 12 13\n",
            "                           \n",
            "       14 15 16 17 18 19 20\n",
            "                           \n",
            "       21 22 23 24 25 26 27\n",
        ));
}

#[test]
fn beginning_of_time_no_context() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("-C0")
        .arg("--")
        .arg("-009999-01-01")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ──┬─────────────────\n",
            "-9999    │ 1  2  3  4  5  6  January\n",
        ));
}

#[test]
fn end_of_time() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("9999-12-31")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ────────────────────\n",
            " 9999   5  6  7  8  9 10 11  December\n",
            "                           \n",
            "       12 13 14 15 16 17 18\n",
            "                           \n",
            "       19 20 21 22 23 24 25\n",
            "                        ┌──\n",
            "       26 27 28 29 30 31│  \n",
        ));
}

#[test]
fn end_of_time_no_context() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("-C0")
        .arg("9999-12-31")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ─────────────────┬──\n",
            " 9999  26 27 28 29 30 31│    December\n",
        ));
}

#[test]
fn no_before_no_after() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("--before=0")
        .arg("--after=0")
        .arg("2026-12-29")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ──────────────┬─────\n",
            " 2026  27 28 29 30 31│ 1  2  January\n",
        ));
}

#[test]
fn no_context() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("--context=0")
        .arg("2026-12-29")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ──────────────┬─────\n",
            " 2026  27 28 29 30 31│ 1  2  January\n",
        ));
}

#[test]
fn context_override() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("--context=2")
        .arg("--after=4")
        .arg("2026-12-29")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ────────────────────\n",
            " 2026  13 14 15 16 17 18 19  December\n",
            "                           \n",
            "       20 21 22 23 24 25 26\n",
            "                     ┌─────\n",
            "       27 28 29 30 31│ 1  2  January\n",
            "       ──────────────┘     \n",
            " 2027   3  4  5  6  7  8  9\n",
            "                           \n",
            "       10 11 12 13 14 15 16\n",
            "                           \n",
            "       17 18 19 20 21 22 23\n",
            "                           \n",
            "       24 25 26 27 28 29 30\n",
        ));
}

#[test]
fn short_year() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("0042-04-20")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ─────┬──────────────\n",
            "   42  30 31│ 1  2  3  4  5  April\n",
            "       ─────┘              \n",
            "        6  7  8  9 10 11 12\n",
            "                           \n",
            "       13 14 15 16 17 18 19\n",
            "                           \n",
            "       20 21 22 23 24 25 26\n",
            "                  ┌────────\n",
            "       27 28 29 30│ 1  2  3  May\n",
            "       ───────────┘        \n",
            "        4  5  6  7  8  9 10\n",
            "                           \n",
            "       11 12 13 14 15 16 17\n",
        ));
}

#[test]
fn short_negative_year() {
    Command::cargo_bin("calaround")
        .unwrap()
        .arg("--")
        .arg("-000043-03-15")
        .assert()
        .success()
        .stdout(concat!(
            "       Su Mo Tu We Th Fr Sa\n",
            "       ────────────────────\n",
            "  -43  17 18 19 20 21 22 23  February\n",
            "                     ┌─────\n",
            "       24 25 26 27 28│ 1  2  March\n",
            "       ──────────────┘     \n",
            "        3  4  5  6  7  8  9\n",
            "                           \n",
            "       10 11 12 13 14 15 16\n",
            "                           \n",
            "       17 18 19 20 21 22 23\n",
            "                           \n",
            "       24 25 26 27 28 29 30\n",
            "         ┌─────────────────\n",
            "       31│ 1  2  3  4  5  6  April\n",
        ));
}
