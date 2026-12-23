package com.teispace.teistro;

import java.util.Map;

/**
 * The change pack a context reads ({@code 03-design/change-packs.md} §4).
 *
 * @param run the run it holds; a day outside it is computed
 * @param sky the hash of the sky it was written over, which is this context's
 * @param hash the SHA-256 of its bytes: which pack it is
 */
public record ChangePackInfo(Interval run, String sky, String hash) {
    static ChangePackInfo of(Map<?, ?> raw) {
        return new ChangePackInfo(Reads.interval(raw.get("run")),
                Reads.string(raw, "sky"), Reads.string(raw, "hash"));
    }
}
