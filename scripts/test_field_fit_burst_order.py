import unittest

from scripts.field_fit_burst_order import (
    ENTER_LOSS,
    LEAVE_LOSS,
    STATIONARY_LOSS,
    Metrics,
    drop_probability,
    ordered_drops,
    shuffled_drops,
    summarize,
    trial,
)


class FieldFitBurstOrderTests(unittest.TestCase):
    def test_transitions_preserve_stationary_loss_fraction(self):
        self.assertAlmostEqual(drop_probability(False, 1), ENTER_LOSS)
        self.assertAlmostEqual(drop_probability(True, 1), 1 - LEAVE_LOSS)
        self.assertEqual(drop_probability(False, 0), 0)
        self.assertEqual(drop_probability(True, 0), 1)
        for interval in (1, 5, 60):
            p = STATIONARY_LOSS
            next_loss = (1 - p) * drop_probability(False, interval) + p * drop_probability(True, interval)
            self.assertAlmostEqual(next_loss, p)
        self.assertAlmostEqual(drop_probability(True, 10_000), p)

    def test_shuffle_preserves_the_exact_trial_and_does_not_mutate(self):
        for seed in range(32):
            ordered = ordered_drops(seed, 720, 5)
            copy = ordered.copy()
            shuffled = shuffled_drops(ordered, seed)
            self.assertEqual(shuffled, shuffled_drops(ordered, seed))
            self.assertEqual(ordered, copy)
            self.assertEqual(len(shuffled), len(ordered))
            self.assertEqual(sum(shuffled), sum(ordered))
            self.assertNotEqual(shuffled, ordered)
        self.assertEqual(trial(0, 720, 5), trial(0, 720, 5))

    def test_age_includes_initial_and_terminal_streaks(self):
        states = [True, True, False, True, False, True, True, True]
        self.assertEqual(summarize(states, 5), Metrics(6, 3, 50 / 8, 15))


if __name__ == "__main__":
    unittest.main()
