# Development Guidelines

## 1. Graphics-Free Development Phase

During the early development phase, the game must be built without final graphics, visual assets, animations, or polished UI.

The goal is to stay focused on:

- gameplay logic;
- networking;
- client/server architecture;
- debugging tools;
- automated tests;
- core MMORPG systems.

Since the project is still in its early stage and no dedicated designer is involved, all gameplay elements should initially be represented using **Gizmos**, debug shapes, placeholders, or simple primitives.

Examples:

- players can be represented by capsules or spheres;
- enemies can be represented by simple colored shapes;
- interaction zones can be displayed as wireframes;
- attacks can be represented with rays, cones, or debug volumes;
- spawn points can be shown as simple markers.

Graphics must remain a replaceable presentation layer. Core gameplay logic must not depend on any visual asset.


## 2. Client/Server Architecture

Because the game is an MMORPG, the project must be split into two separate repositories:

- `game-client`
- `game-server`

### Client Responsibilities

The client is responsible for:

- player input;
- rendering and visual feedback;
- UI;
- local prediction when needed;
- displaying the world state received from the server;
- communicating with the server.

The client must never be treated as a trusted authority.

### Server Responsibilities

The server is responsible for:

- the authoritative world state;
- player action validation;
- combat logic;
- movement validation;
- inventory logic;
- quests;
- economy;
- persistence;
- anti-cheat-sensitive logic.

The server is the single source of truth for all critical gameplay decisions.

The server must also follow a **CQRS architecture** to separate write operations from read operations and enable better optimization of each side independently.

Reference: [CQRS Pattern - Microsoft](https://learn.microsoft.com/en-us/azure/architecture/patterns/cqrs)


## 3. Code Quality and Maintainability

Both codebases must follow the **SOLID principles**.

Reference: [SOLID Principles Explained](https://www.freecodecamp.org/news/solid-principles-explained-in-plain-english/)

The code should be:

- modular;
- easy to test;
- easy to extend;
- loosely coupled;
- explicit in its responsibilities;
- free from unnecessary global state.

Business logic, networking, persistence, and presentation must be clearly separated.


## 4. Testing Requirements

At least **90% of each codebase** must be covered by automated tests.

Reference: [Unit Testing Best Practices - Microsoft](https://learn.microsoft.com/en-us/dotnet/core/testing/unit-testing-best-practices)

Priority should be given to testing critical systems first.

### Server-side test priorities

- player action validation;
- combat calculations;
- movement rules;
- inventory operations;
- loot;
- quests;
- economy;
- persistence;
- security-sensitive behavior;
- command and query handlers.

### Client-side test priorities

- input-to-command mapping;
- state synchronization;
- UI-critical behavior;
- connection error handling;
- prediction or interpolation logic, if used.

A feature should not be considered complete unless it includes relevant tests and does not reduce the global test coverage below the required threshold.


## 5. Game Design Concepts

### Camera and Visual Style

The game is a top-down MMORPG with a pixel art visual direction.

The intended visual style is inspired by games such as **Soulbound**, while keeping the early development phase graphics-free and focused on Gizmos/placeholders first.

Final art direction should prioritize:

- readability;
- clear silhouettes;
- strong visual feedback;
- simple but expressive animations;
- clean distinction between players, enemies, NPCs, loot, and interactive zones.

### Movement and Aiming

The game uses a **WASD movement system**.

The character moves according to the pressed direction keys:

- `W` moves the character upward;
- `A` moves the character left;
- `S` moves the character downward;
- `D` moves the character right.

The camera follows the character, keeping them centered on screen.

The mouse is used to control the character's aim direction. The front of the character must always face the mouse cursor position on screen.

If the player moves backward relative to the cursor direction, the character's movement speed is divided by a configurable factor `X`.

The movement system must support:

- responsive directional movement;
- aim-based character orientation;
- backward movement speed penalty;
- server-side validation;
- real-time multiplayer synchronization;
- combat movement;
- future movement modifiers, such as slows, dashes, roots, knockbacks, or speed buffs.

The server must remain authoritative over movement validation.

### Open World and Mapping

The game world is open and should encourage exploration.

A mapping system must allow players to visualize:

- their current position in the world;
- nearby discovered areas;
- important locations;
- points of interest;
- possible objectives or quest-related markers.

The map should help players understand where they are without removing the sense of exploration.

### Character Creation and Races

During character creation, each player must choose a **race**.

A race defines part of the character identity and may affect:

- available powers;
- passive bonuses;
- weaknesses;
- gameplay style;
- progression options;
- social or world interactions;
- visual identity.

Races should not be purely cosmetic. Each one should provide meaningful gameplay differences while remaining balanced.

### Race Design Rules

Each race should have:

- a clear fantasy;
- unique strengths;
- meaningful weaknesses;
- potential exclusive powers or traits;
- a reason to be chosen beyond raw optimization.

Race bonuses must avoid creating a single obvious best choice.

The goal is to support different playstyles rather than force players into a strict meta.


## 6. Features Roadmap

- [ ] **Movement Controller**

  Implement a WASD-based movement controller.

  Requirements:

    - `W`, `A`, `S`, and `D` move the character in their associated directions;
    - the camera follows the character and keeps them centered on screen;
    - the character's front always faces the mouse cursor position;
    - if the movement direction is backward relative to the cursor direction, the character's speed is divided by a configurable factor `X`;
    - movement must be compatible with server-side validation and multiplayer synchronization.

- [ ] **Character Attributes System**

  Implement a character attributes system based on 4 point-based attributes.

  Requirements:

    - each character has 4 core attributes;
    - each attribute is represented by allocated points;
    - 20 attribute points are available during character creation;
    - players must distribute these 20 points before completing character creation;
    - attribute values should be designed to affect gameplay-relevant systems later.

- [ ] **Experience and Leveling System**

  Implement an experience and leveling system.

  Requirements:

    - characters start at level 1;
    - characters gain experience points through completed actions, such as:
        - killing mobs;
        - completing quests;
        - future progression-related activities;
    - when the required experience threshold is reached, the character levels up;
    - each level-up grants 5 additional attribute points to distribute;
    - experience thresholds should be configurable and easy to balance.

- [ ] **Equipment System**

  Implement a character equipment system.

  Requirements:

    - a character can equip:
        - one weapon;
        - one shield;
        - one armor piece;
    - equipped items can increase character attributes;
    - the equipped weapon defines the character's available basic attack behavior;
    - equipment bonuses must be included when calculating the character's effective stats;
    - equipped items must affect both damage dealt and damage received;
    - equipment rules should be easy to extend later with new item slots or item types.

- [ ] **Inventory System**

  Implement a character inventory system.

  Requirements:

    - each character has an inventory;
    - the inventory can contain up to `X` items;
    - `X` must be configurable;
    - items can be added to and removed from the inventory;
    - inventory capacity rules must be enforced server-side;
    - the system should be compatible with future item types, equipment, loot, trading, and storage features.

- [ ] **Weapon and Attack System**

  Implement a weapon-based attack system.

  Requirements:

    - each weapon is defined by its own combat characteristics:
        - range;
        - attack speed;
        - accuracy;
    - weapons must be split into at least two categories:
        - ranged weapons;
        - melee weapons;
    - ranged weapons fire a projectile when attacking;
    - ranged weapon damage is applied only when the projectile hits a valid target;
    - melee weapons have a very short range;
    - melee weapons do not fire projectiles;
    - melee weapon damage is applied immediately when the attack is validated;
    - attack execution and damage calculation must be validated server-side;
    - the system should be compatible with future weapon types, special effects, critical hits, and character attributes.
