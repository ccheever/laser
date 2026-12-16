## For the lead

The joined builder in oracle/combined.py strips all imports and restores
only shared.lsrk and three native_result functions. Please restore imports
from hazards.lsrk, staging_belt.lsrk and query_pool.lsrk in that builder
for any symbols used by joined groups. The group can stage these modules
directly in its own checks. No change to a record layout is requested.
