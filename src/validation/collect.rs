use super::error::Errors;

pub fn zip_results<A, B>(a: Result<A, Errors>, b: Result<B, Errors>) -> Result<(A, B), Errors> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (Err(mut a), Err(b)) => {
            a.merge(b);
            Err(a)
        }
        (Err(errors), _) | (_, Err(errors)) => Err(errors),
    }
}

pub fn collect_all<T>(
    results: impl IntoIterator<Item = Result<T, Errors>>,
) -> Result<Vec<T>, Errors> {
    let mut collected = Ok(Vec::new());
    for result in results {
        collected = zip_results(collected, result).map(|(mut items, item)| {
            items.push(item);
            items
        });
    }

    collected
}

macro_rules! collect {
    ($one:ident $(,)?) => {
        $one.map(|value| (value,))
    };

    ($first:ident, $($rest:ident),+ $(,)?) => {
        $crate::validation::collect::zip_results(
            $first,
            $crate::validation::collect!($($rest),+),
        )
        .map(|($first, ($($rest,)+))| ($first, $($rest,)+))
    };
}

pub(crate) use collect;
