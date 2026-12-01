//! Reading a provider's tropical longitudes in a sidereal zodiac.
//!
//! The provider is asked for tropical positions and shifted here, because
//! a chart holds **one** ayanamsha and the provider's may not be it
//! (`03-design/chart-foundation.md` §4) — and because the basis matters:
//! a chart applies the nutated ayanamsha where a frame's own
//! `Zodiac::Sidereal` applies the mean one, 18.46 arcseconds apart.
//!
//! This began as the panchanga limb search's private adapter. It is here
//! because the annual chart needs the same thing for the same reason: a
//! solar return read through the mean ayanamsha lands 18 arcseconds from
//! where the chart would read it, which is seven minutes of the Sun's
//! time and about two degrees of lagna
//! (`03-design/annual-chart-measured.md`). A second copy of that shift
//! would be a second thing to get wrong.

use teistro_core::error::Error;
use teistro_core::quantity::{JulianDay, Ut1};
use teistro_core::settings::{AyanamshaBasis, AyanamshaChoice};
use teistro_port_ephemeris::Body;

use crate::ayanamsha::Basis;
use crate::delta_t::DeltaTModel;
use crate::events::Longitudes;
use crate::precession::PrecessionModel;
use crate::scale::tt_of;

/// A source of longitudes in the chart's own zodiac.
///
/// The provider is asked for tropical positions and shifted here, because
/// a chart holds one ayanamsha and the provider's may not be it
/// (`03-design/chart-foundation.md` §4). The shift is evaluated at every
/// instant rather than once for the window: the ayanamsha moves about
/// 0.00014 degrees a day, which over a four-day search is two seconds of
/// the Moon's time — wider than the tolerance the corpus declares.
///
/// ```
/// # use teistro_astro::events::Longitudes;
/// # use teistro_core::error::Error;
/// # use teistro_core::quantity::{JulianDay, Ut1};
/// # use teistro_port_ephemeris::Body;
/// #
/// # struct Still;
/// # impl Longitudes for Still {
/// #     fn longitude_and_speed(&self, _: Body, _: JulianDay<Ut1>) -> Result<(f64, f64), Error> {
/// #         Ok((100.0, 1.0))
/// #     }
/// #     fn describe(&self) -> String {
/// #         "still".to_owned()
/// #     }
/// # }
///
/// use teistro_astro::delta_t::DeltaTModel;
/// use teistro_astro::precession::PrecessionModel;
/// use teistro_astro::sidereal::{Sidereal, Zodiac};
/// use teistro_core::catalogue::Ayanamsha;
/// use teistro_core::settings::AyanamshaBasis;
///
/// let lahiri = Zodiac::of(Some(Ayanamsha::Lahiri.into()), AyanamshaBasis::Mean, PrecessionModel::Vondrak2011, DeltaTModel::TableThenModel);
/// // 100° tropical in 2000 is about 76.14° in Lahiri's zodiac.
/// let sidereal = Sidereal::over(&Still, lahiri);
/// let (longitude, speed) = sidereal.longitude_and_speed(Body::Sun, JulianDay::<Ut1>::J2000)?;
/// assert!((longitude - (100.0 - 23.857)).abs() < 0.002);
/// // Less the ayanamsha's own 50″ a year.
/// assert!(speed < 1.0 && speed > 0.9999);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Debug)]
pub struct Sidereal<'a, S: Longitudes + ?Sized> {
    /// The source the provider answers in.
    pub tropical: &'a S,
    /// The ayanamsha to subtract, or `None` for a tropical reading.
    pub ayanamsha: Option<AyanamshaChoice>,
    /// Whether that ayanamsha carries the nutation.
    pub basis: Basis,
    /// The precession model behind it.
    pub precession: PrecessionModel,
    /// The Delta T model.
    pub delta_t: DeltaTModel,
}

impl<'a, S: Longitudes + ?Sized> Sidereal<'a, S> {
    /// A tropical source read in `zodiac`.
    ///
    /// ```
    /// # use teistro_astro::events::Longitudes;
    /// # use teistro_core::error::Error;
    /// # use teistro_core::quantity::{JulianDay, Ut1};
    /// # use teistro_port_ephemeris::Body;
    /// #
    /// # struct Still;
    /// # impl Longitudes for Still {
    /// #     fn longitude_and_speed(&self, _: Body, _: JulianDay<Ut1>) -> Result<(f64, f64), Error> {
    /// #         Ok((100.0, 1.0))
    /// #     }
    /// #     fn describe(&self) -> String {
    /// #         "still".to_owned()
    /// #     }
    /// # }
    ///
    /// use teistro_astro::delta_t::DeltaTModel;
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_astro::sidereal::{Sidereal, Zodiac};
    /// use teistro_core::catalogue::Ayanamsha;
    /// use teistro_core::settings::AyanamshaBasis;
    ///
    /// // No ayanamsha: the tropical reading as it is.
    /// let tropical = Zodiac::of(None, AyanamshaBasis::Mean, PrecessionModel::Vondrak2011, DeltaTModel::TableThenModel);
    /// let reading = Sidereal::over(&Still, tropical);
    /// assert_eq!(reading.longitude_and_speed(Body::Moon, JulianDay::<Ut1>::J2000)?, (100.0, 1.0));
    /// assert_eq!(reading.describe(), "still");
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    #[must_use]
    pub const fn over(tropical: &'a S, zodiac: Zodiac) -> Sidereal<'a, S> {
        Sidereal {
            tropical,
            ayanamsha: zodiac.ayanamsha,
            basis: zodiac.basis,
            precession: zodiac.precession,
            delta_t: zodiac.delta_t,
        }
    }

    /// The ayanamsha at an instant, degrees, and its rate, degrees a day.
    fn offset(&self, ut1: JulianDay<Ut1>) -> Result<(f64, f64), Error> {
        let Some(choice) = self.ayanamsha else {
            return Ok((0.0, 0.0));
        };
        let (tt, _) = tt_of(ut1, self.delta_t)?;
        let value =
            crate::ayanamsha::value_deg(&choice, tt, self.basis, self.precession, self.delta_t)?;
        // A day on either side gives the mean value's rate by a central
        // difference, a smooth function of the instant; on the true basis
        // the nutation's own rate is added, from the series the value
        // just summed, rather than two more sums a day apart.
        let step = 1.0;
        let mean_at = |days: f64| {
            crate::ayanamsha::value_deg(
                &choice,
                JulianDay::literal(tt.get() + days),
                Basis::Mean,
                self.precession,
                self.delta_t,
            )
        };
        let mean_rate = (mean_at(step)? - mean_at(-step)?) / (2.0 * step);
        let rate = if self.basis == Basis::True {
            let (date1, date2) = tt.split();
            mean_rate + crate::iau::nutation_and_rate(date1, date2).1 * crate::iau::RAD2DEG
        } else {
            mean_rate
        };
        Ok((value, rate))
    }
}

impl<S: Longitudes + ?Sized> Sidereal<'_, S> {
    /// Shifts a grid of tropical readings into the zodiac, instant by
    /// instant.
    ///
    /// The ayanamsha is read **at each instant** rather than once for
    /// the window (the module's third rule), so the shift is a walk
    /// however the readings arrived; what the grid saved is the
    /// ephemeris calls under them, which is the expensive half.
    fn shift<T: Copy>(
        &self,
        ut1: &[JulianDay<Ut1>],
        out: &mut [T],
        apply: impl Fn(T, f64, f64) -> T,
    ) -> Result<(), Error> {
        for (value, at) in out.iter_mut().zip(ut1) {
            let (offset, rate) = self.offset(*at)?;
            *value = apply(*value, offset, rate);
        }
        Ok(())
    }
}

impl<S: Longitudes + ?Sized> Longitudes for Sidereal<'_, S> {
    fn longitude_and_speed(&self, body: Body, ut1: JulianDay<Ut1>) -> Result<(f64, f64), Error> {
        let (longitude, speed) = self.tropical.longitude_and_speed(body, ut1)?;
        let (offset, rate) = self.offset(ut1)?;
        Ok(((longitude - offset).rem_euclid(360.0), speed - rate))
    }

    fn longitude_and_speed_pair(
        &self,
        bodies: [Body; 2],
        ut1: JulianDay<Ut1>,
    ) -> Result<[(f64, f64); 2], Error> {
        let pair = self.tropical.longitude_and_speed_pair(bodies, ut1)?;
        let (offset, rate) = self.offset(ut1)?;
        Ok(pair.map(|(longitude, speed)| ((longitude - offset).rem_euclid(360.0), speed - rate)))
    }

    fn longitudes_and_speeds_at(
        &self,
        bodies: &[Body],
        ut1: JulianDay<Ut1>,
        out: &mut Vec<(f64, f64)>,
    ) -> Result<(), Error> {
        self.tropical.longitudes_and_speeds_at(bodies, ut1, out)?;
        let (offset, rate) = self.offset(ut1)?;
        for (longitude, speed) in out.iter_mut() {
            *longitude = (*longitude - offset).rem_euclid(360.0);
            *speed -= rate;
        }
        Ok(())
    }

    fn longitudes_and_speeds(
        &self,
        body: Body,
        ut1: &[JulianDay<Ut1>],
        out: &mut Vec<(f64, f64)>,
    ) -> Result<(), Error> {
        self.tropical.longitudes_and_speeds(body, ut1, out)?;
        self.shift(ut1, out, |value, offset, rate| {
            ((value.0 - offset).rem_euclid(360.0), value.1 - rate)
        })
    }

    fn longitudes_and_speeds_pair(
        &self,
        bodies: [Body; 2],
        ut1: &[JulianDay<Ut1>],
        out: &mut Vec<[(f64, f64); 2]>,
    ) -> Result<(), Error> {
        self.tropical.longitudes_and_speeds_pair(bodies, ut1, out)?;
        self.shift(ut1, out, |pair, offset, rate| {
            pair.map(|(longitude, speed)| ((longitude - offset).rem_euclid(360.0), speed - rate))
        })
    }

    fn describe(&self) -> String {
        match self.ayanamsha {
            Some(choice) => format!("{} shifted by {choice:?}", self.tropical.describe()),
            None => self.tropical.describe(),
        }
    }

    fn coverage(&self) -> teistro_core::coverage::Coverage {
        self.tropical.coverage()
    }
}

/// A zodiac to read longitudes in: which ayanamsha, on which basis, under
/// which models.
///
/// ```
/// use teistro_astro::delta_t::DeltaTModel;
/// use teistro_astro::precession::PrecessionModel;
/// use teistro_astro::sidereal::{Sidereal, Zodiac};
/// use teistro_core::catalogue::Ayanamsha;
/// use teistro_core::settings::AyanamshaBasis;
///
/// use teistro_astro::ayanamsha::Basis;
///
/// let lahiri = Zodiac::of(Some(Ayanamsha::Lahiri.into()), AyanamshaBasis::Mean, PrecessionModel::Vondrak2011, DeltaTModel::TableThenModel);
/// assert_eq!(lahiri.basis, Basis::Mean);
/// assert!(lahiri.ayanamsha.is_some());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zodiac {
    /// The ayanamsha the day's limbs are measured from, or `None` for a
    /// tropical reading.
    pub ayanamsha: Option<AyanamshaChoice>,
    /// Whether that ayanamsha carries the nutation.
    pub basis: Basis,
    /// The precession model behind it.
    pub precession: PrecessionModel,
    /// The Delta T model.
    pub delta_t: DeltaTModel,
}

impl Zodiac {
    /// The zodiac a chart's own positions are read in: its ayanamsha under
    /// the profile's basis.
    ///
    /// The basis is the whole point of this type. A chart applies the
    /// **nutated** ayanamsha where a plain sidereal frame applies the mean
    /// one, and the two are 18.46 arcseconds apart — which for the Sun is
    /// about seven minutes of time, and for a solar return about two
    /// degrees of lagna (`03-design/annual-chart-measured.md`).
    ///
    /// ```
    /// # use teistro_astro::events::Longitudes;
    /// # use teistro_core::error::Error;
    /// # use teistro_core::quantity::{JulianDay, Ut1};
    /// # use teistro_port_ephemeris::Body;
    /// #
    /// # struct Still;
    /// # impl Longitudes for Still {
    /// #     fn longitude_and_speed(&self, _: Body, _: JulianDay<Ut1>) -> Result<(f64, f64), Error> {
    /// #         Ok((100.0, 1.0))
    /// #     }
    /// #     fn describe(&self) -> String {
    /// #         "still".to_owned()
    /// #     }
    /// # }
    ///
    /// use teistro_astro::delta_t::DeltaTModel;
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_astro::sidereal::{Sidereal, Zodiac};
    /// use teistro_core::catalogue::Ayanamsha;
    /// use teistro_core::settings::AyanamshaBasis;
    ///
    /// // The nutated basis moves the zodiac by the nutation in longitude, -13.9″ in 2000.
    /// let zodiac = |basis| Zodiac::of(Some(Ayanamsha::Lahiri.into()), basis, PrecessionModel::Vondrak2011, DeltaTModel::TableThenModel);
    /// let at = JulianDay::<Ut1>::J2000;
    /// let (mean, _) = Sidereal::over(&Still, zodiac(AyanamshaBasis::Mean)).longitude_and_speed(Body::Sun, at)?;
    /// let (nutated, _) = Sidereal::over(&Still, zodiac(AyanamshaBasis::True)).longitude_and_speed(Body::Sun, at)?;
    /// assert!(((nutated - mean) * 3600.0 - 13.9).abs() < 0.3);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    #[must_use]
    pub const fn of(
        ayanamsha: Option<AyanamshaChoice>,
        basis: AyanamshaBasis,
        precession: PrecessionModel,
        delta_t: DeltaTModel,
    ) -> Zodiac {
        Zodiac {
            ayanamsha,
            basis: match basis {
                AyanamshaBasis::True => Basis::True,
                _ => Basis::Mean,
            },
            precession,
            delta_t,
        }
    }
}
