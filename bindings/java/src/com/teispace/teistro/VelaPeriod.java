package com.teispace.teistro;

/**
 * One of a day's vara vela, kaala vela and kaala ratri (#533).
 *
 * @param vela which stretch
 * @param at when it runs: an eighth of the daylight or of the night
 * @param daytime whether it is an eighth of the daylight
 */
public record VelaPeriod(Vela vela, Interval at, boolean daytime) {}
