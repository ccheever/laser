type O4<T> = Option<Option<Option<Option<T>>>>;
type O16<T> = O4<O4<O4<O4<T>>>>;
type O64<T> = O16<O16<O16<O16<T>>>>;
type O65<T> = Option<O64<T>>;
