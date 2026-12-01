package com.teispace.teistro;

import java.util.List;
import java.util.Map;

/**
 * A consumer profile's document checked ({@link Context#checkProfile}, SR-109).
 *
 * @param id the document's id
 * @param version its version
 * @param hash the SHA-256 of its canonical JSON, which every answer under it
 *     is stamped with (the {@code profile.document} convention)
 * @param canonical its canonical JSON
 * @param settingsHash the hash of the settings it resolves to
 * @param warnings the coherence rules' warnings on those settings
 */
public record ProfileChecked(
        String id, int version, String hash, String canonical, String settingsHash, List<String> warnings) {

    static ProfileChecked read(String text) {
        Map<?, ?> value = Reads.object(Json.read(text));
        return new ProfileChecked(Reads.string(value, "id"), Reads.integer(value, "version"),
                Reads.string(value, "hash"), Reads.string(value, "canonical"), Reads.string(value, "settingsHash"),
                Reads.each(value, "warnings", Reads::string));
    }
}
