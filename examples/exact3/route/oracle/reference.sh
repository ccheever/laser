source "$LANE_ROOT/lane-env.sh"
source oracle/env.sh
route_oracle "$PWD/oracle/reference.rs" -o "$S/reference"
