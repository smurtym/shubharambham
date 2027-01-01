# Sankatahara Chathurthi implementation plan

The calculator accepts the requested Gregorian year, `Location`, and time zone and returns every Sankatahara Chathurthi occurrence in that year. Date selection and naming follow [RULES.md](RULES.md).

## Find the observance dates

1. Search across the requested local year and include neighboring panchang days at both ends. Resolve each complete Chathurthi interval before filtering by the selected date. A tithi that starts in December can produce a January observance, and a moonrise just after midnight on 1 January can belong to 31 December.
2. Find each waning Chathurthi interval from the Moon–Sun longitude difference. Reuse the existing ephemeris and root solver to find the crossings at 216° and 228°. Keep the boundaries as Julian instants and treat the interval as inclusive at the start and exclusive at the end. [Tithi and karana calculation](../../panchang/calc/tithi_karana.rs)
3. For each interval, find the local sunrise-to-sunrise days it overlaps. Use the existing `rise_set` calculation for sunrise and moonrise. Start the moonrise search at the opening sunrise. After each moonrise, advance the search start by 12 hours and stop if that reaches the closing sunrise. Keep moonrises before the closing sunrise. Compare the raw instants and format the times when building the calculation text. Report a missing moonrise in a valid day as absent. An interval whose sunrise boundaries cannot be established has no assignable observance date. [Panchang day](../../panchang/calc/vedic_day.rs), [Moonrise calculation](../../panchang/calc/moon_rise_set.rs)
4. Select the first day with a qualifying moonrise. If no candidate moonrise qualifies, select the last day overlapped by the tithi. This applies the earlier-day tie-break and later-day fallback across all days touched by the interval. Use the local date of the selected day's sunrise as `date` and keep it if it falls within the requested year.

## Build and return the results

- Resolve the Amanta month at the Chathurthi interval and use its month ID and Adhika flag to look up the occurrence name in [RULES.md](RULES.md). Build the `name` field by appending `Sankatahara Chathurthi` to that name, as in `Lambodara Sankatahara Chathurthi`. If the lunar month is unavailable, use `Sankatahara Chathurthi`. Include Angaraki in the `description` when the selected observance date is a Tuesday. [Existing masa calculation](../../panchang/calc/masa.rs)
- Return one `FestivalDetails` entry per selected interval. Include the display name, description, observance date, and `calculation`. Leave `sampradaya` as `null` for the initial single convention. In `calculation`, include the local dates and times for both tithi boundaries and each candidate moonrise, any missing moonrise, and the rule that selected the date.
- Register the calculator under `Sankatahara Chathurthi` and add its enable flag to `festivals/config.json`. The by-name entry point uses that name to select the entire series. The all-festivals entry point merges the enabled calculators' results in date order using the existing response format. [Engine requirements](../requirements.md)

## Verify the calculation

- For each dated test case, compare the candidate moonrises before checking the selected date.
- Check that a moonrise at the tithi start qualifies and one at the end falls in the next tithi. Cover a missing moonrise in a valid day.
- Check that the festival flag controls both entry points and that a query by the festival name returns all of its monthly display names for the requested year.

### Dated test cases

Times use the project's ephemeris and rise convention. They are local to each test location and rounded to the nearest minute for display.

#### Hyderabad

Use `17.385044° N`, `78.486671° E`, and `Asia/Kolkata`.

- **One candidate day.** Chathurthi runs from 08:11 on 25 January 2027 to 06:01 on 26 January, before the 06:53 sunrise. Moonrise at 21:10 qualifies. Expect Lambodara Sankatahara Chathurthi on `2027-01-25`.
- **Neither moonrise qualifies.** Chathurthi runs from 21:49 on 23 February 2027 to 20:41 on 24 February. Moonrise is at 20:45 on 23 February and 21:41 on 24 February. Expect Dwijapriya Sankatahara Chathurthi on the later day, `2027-02-24`.
- **Only the later moonrise qualifies.** Chathurthi runs from 04:21 on 24 April 2027 to 05:42 on 25 April. It begins before sunrise on 24 April, during the preceding panchang day. The 23 April moonrise at 20:53 precedes it, and the 24 April moonrise at 21:47 falls within it. Expect Vikata Sankatahara Chathurthi on `2027-04-24`.
- **Both moonrises qualify.** Chathurthi runs from 20:42 on 23 May 2027 to 22:59 on 24 May. Moonrise is at 21:20 on 23 May and 22:07 on 24 May. Expect Ekadanta Sankatahara Chathurthi on the earlier day, `2027-05-23`.
- **Adhika and regular Jyeshtha.** Chathurthi runs from 21:22 on 3 June 2026 to 23:31 on 4 June. Moonrise at 21:19 on 3 June precedes the start, and moonrise at 22:04 on 4 June qualifies. Expect Vibhuvana Sankatahara Chathurthi on `2026-06-04`. For regular Jyeshtha, the 21:27 moonrise on 3 July qualifies. Expect a separate Krishnapingala Sankatahara Chathurthi result on `2026-07-03`.
- **Tithi begins in the previous year.** Chathurthi runs from 21:04 on 31 December 2012 to 22:00 on 1 January 2013. The 31 December moonrise at 20:28 precedes the start, and the 1 January moonrise at 21:20 qualifies. Expect `2013-01-01` in the 2013 results. The 2012 results exclude this interval.
- **Tithi ends in the following year.** Chathurthi runs from 11:52 on 31 December 2050 to 13:25 on 1 January 2051. The 31 December moonrise at 20:47 qualifies, and the 1 January moonrise at 21:37 follows the end. Expect `2050-12-31` in the 2050 results. The 2051 results exclude this interval.

#### Helsinki

Use `60.1699° N`, `24.9384° E`, and `Europe/Helsinki`.

- **Moonrise after midnight.** Chathurthi runs from 10:38 on 22 June 2027 to 13:13 on 23 June. Moonrise qualifies at 00:28 on 23 June, before the 04:06 sunrise. Expect `date` equal to `2027-06-22` and `calculation` to record the moonrise at `00:28` on `2027-06-23`.

#### Moonrise search at 66° N

Use `66° N`, `24.5637° E`, and `Europe/Helsinki`. Moonrise on 15 December 2027 is at 15:46. The follow-up search starts 12 hours later and finds the 17:48 moonrise on 16 December, after the 11:19 closing sunrise. Expect the 15 December panchang day to contain just its first moonrise. The next moonrise qualifies on `2027-12-16`.
