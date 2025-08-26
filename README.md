LipiDB (SQL DATABASE)

--- 
A simple SQL database built from scratch to understand how databases work internally.

## Components

- Database Schema Design:
    - Define tables, columns, data types, and relationships
    - Store metadata about schema in system tables.
- Storage Engine
    - Handle how data is stored on disk and in memory.
    - Implement basic file I/O and page management.
- SQL Parser:
    - Parse SQL queries into an internal structure (AST)
    - Check syntax and validate schema references.
- Query Executor
    - Execute parsed queries step by step
    - Support SELECT, INSERT, UPDATE, DELETE.
- Query Optimization
    - Transfer queries for better performance.
    - Apply simple rules likle predicate pushdown and join reordering.
- Concurrency Control
    - Manage multiple queries running at the same time.
    - Use locks or MVCC (Multi-Version Concurrency Control)
- Transaction Management
    - Ensure ACID properties (Atomicity, Consistency, Isolation, Durability)
    - Support BEGIN, COMMIT, ROLLBACK

Algorithms
- Query Optimization Algorithms
    - Rule-based optimization (predicate pushdown, projection pruning).
    - Basic cost-based optimizaton for joins and indexes.
- Concurrency Control Algorithms
    - Two-Phase Locking (2PL).
    - Timestamp ordering or MVCC for reads/writes.
- Transaction Management Algorithms
    - Write-Ahead Logging (WAL) for durability.
    - Unfo/Redo logs for recovery.
