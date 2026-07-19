class Simulation:
    total_objects: int
    masses: list[float]
    radii: list[float]
    px: list[float]
    py: list[float]
    vx: list[float]
    vy: list[float]
    deleted: list[bool]

    def __init__(
        self,
        masses: list[float],
        px: list[float],
        py: list[float],
        vx: list[float],
        vy: list[float],
    ) -> None: ...

    def step(self, dt: float) -> None: ...
