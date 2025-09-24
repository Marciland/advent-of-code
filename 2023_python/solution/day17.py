'''https://adventofcode.com/2023/day/17'''
from __future__ import annotations
from os.path import dirname, join
from enum import Enum


class Direction(Enum):
    '''Directions as coordinates'''
    RIGHT = (1, 0)
    LEFT = (-1, 0)
    UP = (0, -1)
    DOWN = (0, 1)

    def is_opposite(self, other: Direction) -> bool:
        'true if self and other are opposites'
        return self.value[0] + other.value[0] == 0 and self.value[1] + other.value[1] == 0


ALL_DIRECTIONS = [Direction.LEFT,
                  Direction.RIGHT, Direction.UP, Direction.DOWN]


class Crucible:
    '''The object that moves through the map'''

    def __init__(self, heat_map: dict):
        self.current_position = (0, 0)
        self.current_direction = None
        self.consecutive_steps = 0
        self.heat_loss = 0
        self.map = heat_map

    def can_move(self, direction: Direction) -> bool:
        'true if crucible can move in the given direction'
        if (self.consecutive_steps == 3 and
                self.current_direction == direction):
            return False
        if self.current_direction is not None and direction.is_opposite(self.current_direction):
            return False
        if (self.current_position[0] + direction.value[0],
                self.current_position[1] + direction.value[1]) not in self.map:
            return False
        return True

    def next_steps(self) -> list[Direction]:
        'list of possible steps to take'
        possible_steps = [
            direction for direction in ALL_DIRECTIONS if self.can_move(direction)]
        return possible_steps


def read_input(file_path: str) -> dict:
    '''formats the day17.input'''
    heat_map = {}
    with open(file_path, 'r', encoding='utf-8') as file_handle:
        file_content = [line.strip() for line in file_handle.readlines()]
    for (y, row) in enumerate(file_content):
        for (x, heat) in enumerate(row):
            heat_map.update({(x, y): heat})
    return heat_map


def solve_part_one(heat_map: dict):
    '''
    from pool to factory
    minimize heat loss
    number = heat loss on enter
    starting top left, not with heat loss
    at most 3 in a line
    no reverse
    whats the least heat loss?
    102
    '''
    crucible = Crucible(heat_map)
    return crucible.next_steps()


def solve_part_two(_heat_map: dict):
    '''
    not yet
    '''


if __name__ == '__main__':
    print('Day 17:')
    day17_input = join(dirname(dirname(__file__)), 'input', 'day17.input')
    print(f'part one: {solve_part_one(read_input(day17_input))}')
    print(f'part two: {solve_part_two(read_input(day17_input))}')
