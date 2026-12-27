# Address lists

Open Piano Tuner suggests addresses while one is typed. It gets a state's list from here once and keeps it on the device. The tool that makes these files,
and says how they are written, is `tools/addresses/` on the branch `main`.

They hold streets, towns, ZIP codes and house numbers, and nothing about people. They were made from the addresses of
[Overture Maps](https://docs.overturemaps.org/guides/addresses/), release 2026-12-16.0: shortened, sorted, and without places on the map, flats and names.

## Whose data it is

- The [National Address Database](https://www.transportation.gov/gis/national-address-database) of the U.S. Department of Transportation and the
  states, tribes and counties that take part in it. It is offered as it is, without any warranty, and isn't meant for mailing lists.
- States, counties and cities, collected by [OpenAddresses](https://openaddresses.io). Some ask to be named, under
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/): among them counties of California, Hillsborough and Manatee County in Florida, Clarke and DeKalb County in Georgia,
  the City of Boise in Idaho, and Waupaca County in Wisconsin. Others have terms of their own, such as NYC Open Data and Oakland, Kent, Muskegon and
  Allegan County in Michigan.
- The names of towns by ZIP code, where a source has none, are from [GeoNames](https://www.geonames.org), under CC BY 4.0.

[Overture's list](https://docs.overturemaps.org/attribution) names every source with its license.
