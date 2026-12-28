"""Preserve exact order, byte content, multiplicity and process status."""
from dataclasses import dataclass


@dataclass(frozen=True)
class Observation:
    status: int
    output: bytes


def compare(reference: Observation, candidate: Observation):
    if reference.status != candidate.status:
        raise AssertionError(f'Exit status differs: {reference.status} != {candidate.status}')
    if reference.output != candidate.output:
        raise AssertionError(f'Ordered output differs: {reference.output!r} != {candidate.output!r}')
