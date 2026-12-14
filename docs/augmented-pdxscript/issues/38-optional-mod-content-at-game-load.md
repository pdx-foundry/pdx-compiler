# Optional mod content at game load

Type: prototype
Status: open
Blocked by: 04, 26
Map: [Augmented PDXScript](../map.md)

## Question

Can an author ship one build that adds a technology only when the player enables another mod, without Stellaris reading references to missing content? Which cases can the language reliably support?

Use this candidate syntax to show the idea. The partner mod supplies `tech_shared_sensors`.

```pdx
when_mod = partner {
    tech_resonance: technology = {
        prerequisites = { tech_shared_sensors }
        # Other fields omitted
    }
}
```

Build two throwaway mods. Show the source, emitted files and what the player sees. Keep the main mod unchanged across tests. The author can check the optional code against a compiler dependency or external declarations even when the player's playset omits the partner.

### Starting point

An isolated Stellaris 4.6.1 test used this entry in a technology file.

```pdx
inline_script = {
    script = compat/if_partner
    CONTENT = resonance/partner_technology
}
```

The main mod supplied an empty `common/inline_scripts/compat/if_partner.txt`. The partner supplied the same path containing `inline_script = "$CONTENT$"`. When the partner's file won, Stellaris parsed the nested technology. With only the fallback, it skipped the definition. A separate technology with `potential = { always = no }` still logged an invalid prerequisite.

### What to verify

- Test the partner absent, installed but disabled, and enabled in both playset orders. Check that the technology exists only when intended and inspect `error.log` for missing references. Record any descriptor requirements.
- Show how two independently built mods could agree on the file path. Test two mods that both use the same partner. Identify where Stellaris accepts an inline script and try one unsupported placement, such as inside a prerequisite list.
- Show how the checker catches a misspelled partner id and an unconditional reference to the optional technology.
- Compare the single-build approach with a separate compatibility patch generated from the same source for a third-party mod that supplies no matching script.

Review the examples with the author. Decide which approach, if any, belongs in the first release and what restrictions authors would need to understand.

Inputs include [What PDXScript already provides for reuse and generation](04-what-pdxscript-already-provides-for-reuse-and-generation.md) and [Other mods and external id declarations](26-other-mods-and-external-id-declarations.md).
