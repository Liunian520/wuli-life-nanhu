# Ordinary journal photo review

This changes only the standard Sightseeing/Daily photo review presentation. Existing capture, album texture ownership, photo content, progression, activity initiation and other modes are untouched.

1. Photo caption and state have a dedicated header instead of overlapping the upper-left image pixels.
2. Real textures use centered aspect-preserving full-image fitting; no crop.
3. Previous and next buttons are explicit. Left/right keys and clicking the image still cycle.
4. Three separately hit-tested direct page selectors show capture status.
5. Current selected and empty/filled page are clearly distinguished; navigation consumes the click before the activity affordance.

Tests cover independent header/image rectangles, centered aspect fitting, both circular navigation directions, direct page selection and separation from the activity button, and logical-to-screen hit alignment in five desktop/landscape/portrait dimensions. The existing panel as a whole scales on small screens; minimum touch-target certification is not claimed. Runtime ordinary Web photo capture and review need actual separate verification before release.