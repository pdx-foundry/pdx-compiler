# Stellaris library format and validation

Type: grilling
Status: open
Blocked by: 21, 26, 27
Map: [Augmented PDXScript](../map.md)

## Question

What format lets the generator, compiler and language server exchange a portable Stellaris library, and how do they verify it?

Show how one technology id and one scripted effect with an inferred scope and a required parameter are represented. Decide how the generator records provenance, detects incomplete extraction and enforces the content limits. Specify how a reader handles incompatible formats, damaged data and a library whose contents disagree with the requested revision.

Cover portable dependency libraries too. Show how a snapshot of a Workshop mod identifies its source and how the reader distinguishes it from a Stellaris library.

Show how both libraries represent a localization key and its available languages without storing the text. See [Reading Stellaris localization files](27-reading-stellaris-localization-files.md).

Inputs include [Vanilla data supply](21-vanilla-data-supply.md), [Other mods and external id declarations](26-other-mods-and-external-id-declarations.md) and [What the compiler needs from a Stellaris installation](07-what-the-compiler-needs-from-a-stellaris-installation.md).
