# AI-Assisted Development — Human-Directed System Design

The project owner directed the product concept, user workflows, feature requirements, system structure, vault lifecycle, security expectations, Windows integration design, interaction model and iterative refinement. AI coding tools generated the source code under that direction.

This is an **AI-assisted implementation of a human-directed design**. It is not a claim that the project owner manually typed every line of Rust or PowerShell.

## Engineering work represented

- Decomposing folder protection into lock, temporary unlock, permanent unlock, recovery, password change and relock states.
- Designing a vault lifecycle with authenticated encryption, separate password/recovery access and verification before source deletion.
- Thinking through interrupted writes, file conflicts, low disk space and unsupported filesystem objects.
- Separating the cryptographic engine from Windows-specific filesystem and UI integration.
- Designing Explorer shell integration and install/uninstall rollback.
- Iterating on the interaction model and testing strategy.

AI coding tools produced the code. The project owner supplied direction, reviewed generated implementation, refined behaviour and drove validation and corrections. Claims about runtime or security assurance are limited to TESTING.md and SECURITY.md.

## Portfolio headline

**Human-Designed Folder Security · AI-Assisted Rust and Windows Implementation**

A Windows application design covering cryptographic storage, filesystem transaction flows, recovery, relocking and shell integration, implemented with AI coding tools.
