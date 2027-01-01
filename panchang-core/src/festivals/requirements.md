# Festivals engine requirements

## Purpose and inputs

The `festivals` engine in `panchang-core` calculates festival dates for a given year and place. Call `calculate_festivals(year, lat, lon, timezone)` for all enabled festivals, or `calculate_festivals_by_name(year, lat, lon, timezone, festival_name)` for one festival. Use the exact configuration name to select a festival. For example, `Sankatahara Chathurthi` selects the entire monthly series, and the results carry their individual display names. Both functions return the requested year and place and the matching festival occurrences.

Both functions accept Gregorian years from 1950 through 2100, latitudes from −66° through 66°, and longitudes from −180° through 180°, with inclusive bounds. An input outside those ranges causes a panic before any festival calculation runs. The engine sets up the ephemeris once at the start of each valid request.

## Per-festival organization

Give each festival its own subfolder under `panchang-core/src/festivals/`. Each subfolder contains the calculation implementation and two documents.

- `RULES.md` explains the applicable calculation rules and their variations in plain language, with worked examples using real dates and places.
- `IMPLEMENT.md` describes how the implementation finds every occurrence of the festival in a given year.

## Calculation and results

- Return every occurrence of the requested festival in the given year and place. Recurring festivals such as Ekadashi and Sankata Hara Chathurthi can have multiple occurrences in a year.
- Support a distinct name for each occurrence when names vary by month. This applies to recurring festivals such as Ekadashi and Sankata Hara Chathurthi, as well as Ravi Sankramana.
- Apply the rules for each relevant sampradaya where they differ. For festivals such as Ekadashi and Srirama Navami, Vaishnava rules may produce a different date. When the dates differ, return a separate dated result for each sampradaya and identify the tradition in each result.
- Include debug information for each returned date that explains the rule applied and how the date was selected, so a reader can verify the calculation.

## Output format

Return a JSON object containing the requested `year` as an integer, `location` serialized using the existing [`Location`](../panchang/output_structure/structure.rs) type, and `timezone` as an IANA time zone identifier. The `festivals` field is an array with one entry per returned occurrence. Use `[]` when there are no occurrences.

Each entry contains these fields.

- `name` is the display name of the occurrence, including its monthly name when applicable.
- `description` is a short explanation of the festival.
- `date` is the observance date in the requested time zone, formatted as `YYYY-MM-DD`.
- `sampradaya` is the name of the applicable tradition, or `null` for a result shared across traditions or without a tradition-specific rule.
- `calculation` is a human-readable string that records the rule applied, the values used in the calculation, and how they led to the selected date. Show relevant times in the requested time zone and use line breaks to make the details easy to scan.

The example uses `<local time>` placeholders for values supplied by the calculation.

```json
{
  "year": 2024,
  "location": {
    "lat": 28.6139,
    "lon": 77.2090
  },
  "timezone": "Asia/Kolkata",
  "festivals": [
    {
      "name": "Makar Sankranti",
      "description": "Makar Sankranti is a Hindu festival dedicated to the deity Surya.",
      "date": "2024-01-14",
      "sampradaya": null,
      "calculation": "Sun reaches 270° at <local time>.\nSunrise at <local time>.\nSunset at <local time>.\nThe Sun reaches 270° before sunset, so the festival is observed on the same local date."
    }
  ]
}
```

## Festival availability

Use flags in a configuration file to determine which festivals are available for calculation and output. Calculate a requested festival only when its flag is enabled. Skip disabled festivals even when their implementation subfolder exists. Changing a flag enables or disables a festival without changing the source folder structure.

The current engine reads flags from [`config.json`](config.json), which is bundled at build time. Set the festival's flag to `true` or `false` and rebuild `panchang-core` to change its availability. A named request for an unknown or disabled festival returns an empty `festivals` array.
