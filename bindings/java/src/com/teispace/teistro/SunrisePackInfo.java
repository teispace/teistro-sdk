package com.teispace.teistro;

import java.util.Map;

/**
 * The sunrise pack a context reads ({@code 03-design/sunrise-packs.md} §4).
 *
 * @param run the run it holds; a day outside it is computed
 * @param places how many places it holds; another place's sunrises are computed
 * @param sky the hash of the sky it was written over, which is this context's
 * @param hash the SHA-256 of its bytes: which pack it is
 */
public record SunrisePackInfo(Interval run, int places, String sky, String hash) {
    static SunrisePackInfo of(Map<?, ?> raw) {
        return new SunrisePackInfo(Reads.interval(raw.get("run")), Reads.integer(raw, "places"),
                Reads.string(raw, "sky"), Reads.string(raw, "hash"));
    }
}
