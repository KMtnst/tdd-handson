from dataclasses import dataclass
@dataclass
class Dollar:
    amount: int

    def times(self, multiplier: int) -> None:
        self.amount = self.amount * multiplier
