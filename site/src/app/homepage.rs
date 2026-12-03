use fops::prelude::*;

pub fn homepage() -> impl Into<Component> {
    body().c([div()
        .attribute(
            "style",
            "margin: 0px auto;width:800px;background-color:#F0A0A0",
        )
        .c([
            h1().c("Hello world!"),
            p().c("Hello world :3"),
            p().c("This is another paragraph"),
            canvas()
                .attribute("id", "boo")
                .attribute("width", "500")
                .attribute("height", "500"),
            script().c(r#"
                const canvas = document.getElementById("boo")
                const gl = canvas.getContext("webgl2")

                const vertexSource = `
                    #version 300 es

                    attribute vec2 a_position;

                    void main() {
                        gl_Position = vec4(a_position, 0, 1);
                    }
                `

                const fragmentSource = `
                    #version 300 es
                    precision highp float;

                    out vec4 fragColor;

                    attribute vec2 a_uv;

                    void main() {
                        fragColor = vec4(a_uv, 0, 1);
                    }
                `

                const vertexShader = gl.createShader(gl.VERTEX_SHADER)
                gl.shaderSource(vertexShader, vertexSource.trim())
                gl.compileShader(vertexShader)

                const fragmentShader = gl.createShader(gl.FRAGMENT_SHADER)
                gl.shaderSource(fragmentShader, fragmentSource.trim())
                gl.compileShader(fragmentShader)

                const program = gl.createProgram()
                gl.attachShader(program, vertexShader)
                gl.attachShader(program, fragmentShader)
                gl.linkProgram(program)
                gl.useProgram(program)

                const vertices = [
                    [-1, -1, 0],
                    [1, -1, 0],
                    [1, 1, 0],
                ]
                const vertexData = new Float32Array(vertices.flat());
                gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
                gl.bufferData(gl.ARRAY_BUFFER, vertexData, gl.STATIC_DRAW);

                const vertexPosition = gl.getAttribLocation(program, "vertexPosition");
                gl.enableVertexAttribArray(vertexPosition);
                gl.vertexAttribPointer(vertexPosition, 3, gl.FLOAT, false, 0, 0);

                gl.drawArrays(gl.TRIANGLES, 0, vertices.length);
            "#),
        ])])
}
