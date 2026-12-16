pub(crate) fn alike(a:&Json,b:&Json)->bool{
    use crate::export::refs::tape;
    laser_forma::forma_export_json_alike(&tape(a),&tape(b)).unwrap()
}
