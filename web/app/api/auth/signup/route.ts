import { forwardPost } from "../../../call-server";

export const POST = (request: Request) => forwardPost(request, "/auth/signup");
