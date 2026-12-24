use crate::examples_error::ExamplesError;
use couchbase::collection::Collection;
use couchbase::options::kv_binary_options::IncrementOptions;

pub async fn counter_example(collection: Collection) -> Result<(), ExamplesError> {
    // #tag::counterexample[]
    let counter_doc_id = "counter-doc";
    // Increment by 1, or create the document with the value 1 if it doesn't exist
    collection
        .binary()
        .increment(&counter_doc_id, IncrementOptions::new().initial(1))
        .await?;
    // Decrement by 1
    collection.binary().decrement(&counter_doc_id, None).await?;
    // Increment by 5
    collection
        .binary()
        .increment(&counter_doc_id, IncrementOptions::new().delta(5))
        .await?;
    // #end::counterexample[]

    Ok(())
}
