use crate::model_loader::ModelData;
use ndarray::Array4;
use ort::{session::Session, value::Tensor};

pub struct InferenceSession {
    pub session: Session,
}

impl InferenceSession {
    /// Initializes a new ONNX session from ModelData.
    pub fn new(model_data: &ModelData) -> Result<Self, Box<dyn std::error::Error>> {
        let model_bytes = model_data.load_model()?;
        let env = ort::init().build()?;

        let session = Session::builder(&env)?
            .commit_from_memory(&model_bytes)?;

        Ok(Self { session })
    }

    /// Runs inference on the provided 4D f32 input tensor.
    pub fn run_inference(
        &mut self,
        input_data: Array4<f32>,
    ) -> Result<Array4<f32>, Box<dyn std::error::Error>> {
        let input_name = self
            .session
            .inputs()
            .first()
            .ok_or("ONNX model has no inputs")?
            .name()
            .to_string();
        let output_name = self
            .session
            .outputs()
            .first()
            .ok_or("ONNX model has no outputs")?
            .name()
            .to_string();

        let shape: Vec<usize> = input_data.shape().to_vec();
        let raw_data = input_data.into_raw_vec();
        let input_tensor = Tensor::from_array((shape, raw_data))?;

        let outputs = self.session.run(ort::inputs![input_name => input_tensor])?;

        let output_value = outputs
            .get(&output_name)
            .ok_or_else(|| format!("Output '{}' not found in session outputs", output_name))?;

        let (out_shape, data) = output_value.try_extract_tensor::<f32>()?;
        let dims: Vec<usize> = out_shape.iter().map(|&d| d as usize).collect();

        if dims.len() != 4 {
            return Err(format!("Expected 4D output tensor, got shape {:?}", dims).into());
        }

        let result = Array4::from_shape_vec((dims[0], dims[1], dims[2], dims[3]), data.to_vec())
            .map_err(|e| format!("Error converting output to Array4: {}", e))?;

        Ok(result)
    }
}
