# TenPercent

A multiplayer pool-based strategy game where players compete to avoid the losing square.

## Overview

- **Players:** 2-16
- **Entry Cost:** 1,000 chips per game
- **Duration:** 1 minute (12 rounds)
- **Round Length:** 6 seconds (5s movement + 1s results)

## Core Mechanics

### Setup
- Each player starts with 1,000 chips
- Four squares are available for chip placement
- Players must place their entire stack in a single square

### Game Loop (per round)

1. **Movement Phase (5 seconds)**
   - Players can freely move their stack between squares
   - Entire stack must remain together (no splitting)

2. **Lock & Results Phase (1 second)**
   - Chips are locked in their current square
   - The square with the **highest total chips** loses
   - Each player in that square loses **10%** of their stack
   - The lost chips are redistributed to players in the other three squares
   - Results are displayed so players know if they won or lost the round

### Win Condition
- After 12 rounds, the game ends
- Players keep whatever chip balance they have remaining
- To play again, players must wager another 1,000 chips

## UI Design

### Layout (Minimal)

```
        ┌─────────────────┐
        │      1,247      │  <- Player's current chip count
        └─────────────────┘

    ┌─────────────┬───────────────────┐
    │             │                   │
    │    1,200    │      3,500        │
    │      0%     │        0%         │
    │             │                   │
    ├─────────────┼───────────────────┤
    │             │                   │
    │    2,800    │      1,500        │
    │      0%     │       83%         │
    │             │                   │
    └─────────────┴───────────────────┘
```

### Square Display

- **Size:** Each square scales proportionally to its total chip count
- **Top Number (large):** Total chips in that square
- **Bottom Number (small):** Player's percentage of chips in that square (0% if not in square)

### Design Principles

- Minimal interface with no unnecessary elements
- Visual hierarchy through square sizing shows chip distribution at a glance
- Player's chip count prominently displayed above the grid

## Strategy Considerations

- Anticipate where other players will place their chips
- Avoid being in the majority square when chips lock
- Balance between hiding in smaller pools vs. positioning for redistribution gains
- Mind games and bluffing during the 5-second movement windows

