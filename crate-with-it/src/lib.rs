use foundations::Error;

pub fn exported_function() -> Option<Error> {
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        let result = vec![1; 10];
        assert_eq!(result.into_iter().sum::<u8>(), 10);
    }
}
