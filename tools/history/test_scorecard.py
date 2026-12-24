"""Tests of the scorecard's reference: python3 -m unittest discover tools/history"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import scorecard  # noqa: E402


class UndividedIndia(unittest.TestCase):
    def test_the_parts_sum_to_the_whole_until_the_partition(self):
        pop = {"IND": {1946: 95.0, 1947: 90.0}, "PAK": {1946: 10.0, 1947: 11.0}, "BGD": {1946: 12.0}}
        gdppc = {"IND": {1946: 1000.0, 1947: 990.0}}
        scorecard.divide_india(pop, gdppc, {1946: 100.0, 1947: 80.0})
        self.assertEqual(pop["IND"], {1946: 78.0, 1947: 90.0})
        self.assertEqual(gdppc["PAK"], {1946: 1000.0})
        self.assertEqual(gdppc["BGD"], {1946: 1000.0})

    def test_the_reference_counts_india_once(self):
        ref = scorecard.Reference()
        members = [(c, 1.0) for c in ("IND", "PAK", "BGD")]
        # Census of 1931: 338.2 million without Burma.
        self.assertAlmostEqual(
            scorecard.aggregate(ref, members, 1931)["population"] / 338.2e6, 1.0, delta=0.02
        )


if __name__ == "__main__":
    unittest.main()
